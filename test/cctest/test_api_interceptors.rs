// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-interceptors.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{strcmp, strncmp};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_exception::{ExceptionContext, ExceptionPropagationMessage, TryCatch};
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilderWithFunctionObjectI32Void, FastApiCallbackOptions, Int64Representation,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, GetIsolate, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{
    DONT_DELETE, DONT_ENUM, NONE, Object, Private, PropertyAttribute, PropertyDescriptor, READ_ONLY, SideEffectType,
};
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_platform::{PageAllocatorPermission, PageAllocatorVtable};
use crate::include::v8_primitive::{Boolean, Int32, Integer, Name, Number, String, Symbol, Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, PropertyHandlerFlags, Signature, Template,
    property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_ptr___wrap_iter_6;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance_4, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::span::span;
use crate::lib::string::{add_move_str, add_str_move, basic_string, strstr};
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::lib::vector::{VectorDefineNamedOwnICInterceptorConfig, VectorI32Allocator, VectorStringAllocator};
use crate::opaque::HeapObjectSizeTag;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_not_null, cmp_eq_impl_13, cmp_eq_impl_ptr_ptr, v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::strings::sn_print_f;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ACQUIRE_LOAD, MAX_UINT32};
use crate::src::debug::debug_interface::{EvaluateGlobalMode, evaluate_global};
use crate::src::flags::flags::{FlagList, FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::contexts;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::ScriptContextTable;
use crate::src::objects::fixed_array::TaggedArrayBaseScriptContextTable;
use crate::src::objects::heap_object::{HeapObject, is_js_global_proxy_heap_object};
use crate::src::objects::js_objects::{JSGlobalObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::oddball::Null;
use crate::src::objects::property_details::ABSENT;
use crate::src::objects::tagged::{Tagged, TaggedJSPrototype};
use crate::src::objects::union::Union;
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
use crate::third_party::libc__::src::src::string;

pub const API_INTERCEPTOR_TAG: u16 = 1;

pub unsafe fn returns42(info: *const FunctionCallbackInfo<Value>) {
    ReturnValue::<Value>::set_i32(&mut FunctionCallbackInfo::<Value>::get_return_value(info), 42);
}

pub unsafe fn return239_callback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
    ApiTestFuzzer::fuzz();
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(return239_callback_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>)),
    );
    ReturnValue::<Value>::set_local::<String>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_str(c"bad value".as_ptr()),
    );
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num(239.0),
    );
}

pub unsafe fn return239_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    return239_callback(rt::same_bytes(p0), p1)
}

pub unsafe fn empty_interceptor_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_interceptor_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn empty_interceptor_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    empty_interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn empty_interceptor_query(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    empty_interceptor_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn empty_interceptor_deleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_interceptor_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    empty_interceptor_deleter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn empty_interceptor_enumerator(info: *const PropertyCallbackInfo<Array>) {}

pub unsafe fn empty_interceptor_definer_with_side_effect(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let result = compile_run_str(c"interceptor_definer_side_effect()".as_ptr());
    if !Value::is_null(Local::<Value>::arrow(&raw const result)) {
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn empty_interceptor_definer_with_side_effect_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    empty_interceptor_definer_with_side_effect(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn simple_getter_impl(name_str: Local<String>, info: *const FunctionCallbackInfo<Value>) {
    let self_ = FunctionCallbackInfo::<Value>::this_(info);
    ReturnValue::<Value>::set_local::<Value>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const self_),
            Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local(String::concat(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                v8_str(c"accessor_".as_ptr()),
                name_str,
            )),
        )),
    );
}

pub unsafe fn simple_setter_impl(name_str: Local<String>, info: *const FunctionCallbackInfo<Value>) {
    let self_ = FunctionCallbackInfo::<Value>::this_(info);
    let value = FunctionCallbackInfo::<Value>::index(info, 0);
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const self_),
        Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        Local::<Value>::from_local(String::concat(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            v8_str(c"accessor_".as_ptr()),
            name_str,
        )),
        value,
    ));
}

pub unsafe fn simple_getter_callback(args: *const FunctionCallbackInfo<Value>) {
    let name_str = FunctionCallbackInfo::<Value>::data_v2(args).as_value().as_string();
    simple_getter_impl(name_str, args);
}

pub unsafe fn simple_setter_callback(info: *const FunctionCallbackInfo<Value>) {
    let name_str = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_string();
    simple_setter_impl(name_str, info);
}

pub unsafe fn symbol_getter_callback(info: *const FunctionCallbackInfo<Value>) {
    let name = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_name();
    check!(Value::is_symbol(Local::<Name>::arrow(&raw const name) as *const Value), c"name->IsSymbol()");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let sym = name.as_symbol();
    if Value::is_undefined(Local::<Value>::arrow(&Symbol::description(Local::<Symbol>::arrow(&raw const sym), isolate)))
    {
        return;
    }
    simple_getter_impl(Symbol::description(Local::<Symbol>::arrow(&raw const sym), isolate).as_string(), info);
}

pub unsafe fn symbol_setter_callback(info: *const FunctionCallbackInfo<Value>) {
    let name = FunctionCallbackInfo::<Value>::data_v2(info).as_value().as_name();
    check!(Value::is_symbol(Local::<Name>::arrow(&raw const name) as *const Value), c"name->IsSymbol()");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let sym = name.as_symbol();
    if Value::is_undefined(Local::<Value>::arrow(&Symbol::description(Local::<Symbol>::arrow(&raw const sym), isolate)))
    {
        return;
    }
    simple_setter_impl(Symbol::description(Local::<Symbol>::arrow(&raw const sym), isolate).as_string(), info);
}

pub unsafe fn interceptor_getter(generic_name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if Value::is_symbol(Local::<Name>::arrow(&raw const generic_name) as *const Value) {
        return Intercepted::No;
    }
    let name = generic_name.as_string();
    rt::object!(
        utf8 = Utf8Value::construct(PropertyCallbackInfo::<Value>::get_isolate(info), Local::<Value>::from_local(name))
    );
    let name_str = Utf8Value::deref(utf8);
    let mut prefix: [i8; 13] = const { rt::chars(b"interceptor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *(&raw mut prefix as *mut i8).offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *(&raw mut prefix as *mut i8).offset(i as isize) {
            return Intercepted::No;
        }
        i = i.wrapping_add(1);
    }
    let self_ = PropertyCallbackInfo::<Value>::holder(info).as__2();
    ReturnValue::<Value>::set_local::<Value>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
            Local::<Object>::arrow(&raw const self_),
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Private::for_api(PropertyCallbackInfo::<Value>::get_isolate(info), v8_str(name_str.offset(i as isize))),
        )),
    );
    Intercepted::Yes
}

pub unsafe fn interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn interceptor_setter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if Value::is_symbol(Local::<Name>::arrow(&raw const generic_name) as *const Value) {
        return Intercepted::No;
    }
    let name = generic_name.as_string();
    // Intercept accesses that set certain integer values, for which the name does
    // not start with 'accessor_'.
    rt::object!(
        utf8 =
            Utf8Value::construct(PropertyCallbackInfo::<Boolean>::get_isolate(info), Local::<Value>::from_local(name))
    );
    let name_str = Utf8Value::deref(utf8);
    let mut prefix: [i8; 10] = const { rt::chars(b"accessor_") };
    let mut i: i32 = 0;
    while *name_str.offset(i as isize) != 0 && *(&raw mut prefix as *mut i8).offset(i as isize) != 0 {
        if *name_str.offset(i as isize) != *(&raw mut prefix as *mut i8).offset(i as isize) {
            break;
        }
        i = i.wrapping_add(1);
    }
    if *(&raw mut prefix as *mut i8).offset(i as isize) == 0 {
        return Intercepted::No;
    }
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info));
    if Value::is_int32(Local::<Value>::arrow(&raw const value))
        && Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const value), context))
            < 10000
    {
        let self_ = PropertyCallbackInfo::<Boolean>::holder(info).as__2();
        let symbol = Private::for_api(PropertyCallbackInfo::<Boolean>::get_isolate(info), name);
        Maybe::<bool>::from_just_mut(&mut Object::set_private(
            Local::<Object>::arrow(&raw const self_),
            context,
            symbol,
            value,
        ));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn generic_interceptor_getter(
    generic_name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let str_: Local<String> = if Value::is_symbol(Local::<Name>::arrow(&raw const generic_name) as *const Value) {
        let name = Symbol::description(Local::<Symbol>::arrow(&generic_name.as_symbol()), isolate);
        if Value::is_undefined(Local::<Value>::arrow(&raw const name)) {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_sym_".as_ptr()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(name)));
        let name_str = Utf8Value::deref(utf8);
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_str_".as_ptr()), name)
    };
    let self_ = PropertyCallbackInfo::<Value>::holder(info);
    ReturnValue::<Value>::set_local::<Value>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const self_),
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local(str_),
        )),
    );
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    generic_interceptor_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn generic_interceptor_query(
    generic_name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::get_isolate(info);
    let str_: Local<String> = if Value::is_symbol(Local::<Name>::arrow(&raw const generic_name) as *const Value) {
        let name = Symbol::description(Local::<Symbol>::arrow(&generic_name.as_symbol()), isolate);
        if Value::is_undefined(Local::<Value>::arrow(&raw const name)) {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_sym_".as_ptr()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(utf8 = Utf8Value::construct(isolate, Local::<Value>::from_local(name)));
        let name_str = Utf8Value::deref(utf8);
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(isolate, v8_str(c"_str_".as_ptr()), name)
    };
    let self_ = PropertyCallbackInfo::<Integer>::holder(info);
    let mut attributes: PropertyAttribute = 0;
    let mut exists = false;
    if Maybe::<bool>::to(
        &Object::get_property_attributes_with_out_attributes(
            Local::<Object>::arrow(&raw const self_),
            Isolate::get_current_context(isolate),
            Local::<Value>::from_local(str_),
            &raw mut attributes,
        ),
        &raw mut exists,
    ) {
        if !exists {
            return Intercepted::No;
        }
        ReturnValue::<Integer>::set_i32(
            &mut PropertyCallbackInfo::<Integer>::get_return_value(info),
            attributes as i32,
        );
    }
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    generic_interceptor_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn generic_interceptor_setter(
    generic_name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Boolean>::get_isolate(info);
    let str_: Local<String> = if Value::is_symbol(Local::<Name>::arrow(&raw const generic_name) as *const Value) {
        let name = Symbol::description(Local::<Symbol>::arrow(&generic_name.as_symbol()), isolate);
        if Value::is_undefined(Local::<Value>::arrow(&raw const name)) {
            return Intercepted::No;
        }
        String::concat(PropertyCallbackInfo::<Boolean>::get_isolate(info), v8_str(c"_sym_".as_ptr()), name.as_string())
    } else {
        let name = generic_name.as_string();
        rt::object!(
            utf8 = Utf8Value::construct(
                PropertyCallbackInfo::<Boolean>::get_isolate(info),
                Local::<Value>::from_local(name)
            )
        );
        let name_str = Utf8Value::deref(utf8);
        if *name_str as u8 != b'$' {
            return Intercepted::No;
        }
        String::concat(PropertyCallbackInfo::<Boolean>::get_isolate(info), v8_str(c"_str_".as_ptr()), name)
    };
    let self_ = PropertyCallbackInfo::<Boolean>::holder(info);
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const self_),
        Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info)),
        Local::<Value>::from_local(str_),
        value,
    ));
    Intercepted::Yes
}

pub unsafe fn generic_interceptor_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    generic_interceptor_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn add_accessor(
    isolate: *mut Isolate,
    templ: Local<FunctionTemplate>,
    name: Local<Name>,
    getter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    setter: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
) {
    let getter_templ = FunctionTemplate::make(
        isolate,
        getter,
        Local::<Data>::from_local_name(name),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    let setter_templ = FunctionTemplate::make(
        isolate,
        setter,
        Local::<Data>::from_local_name(name),
        Local::<Signature>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
        std::ptr::null::<CFunction>(),
        0,
        0,
        0,
    );
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))) as *mut Template,
        name,
        getter_templ,
        setter_templ,
        NONE,
    );
}

pub unsafe fn add_string_only_interceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
) {
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            getter,
            setter,
            None,
            None,
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            property_handler_flags::ONLY_INTERCEPT_STRINGS,
        ),
    );
}

pub unsafe fn add_interceptor(
    templ: Local<FunctionTemplate>,
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
) {
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            getter,
            setter,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
}

pub unsafe fn dummy_indexed_property_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            dummy_indexed_property_getter_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_indexed_property_getter(p0, p1) as u32
}

pub unsafe fn dummy_named_property_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            dummy_named_property_getter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_named_property_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn dummy_indexed_property_definer(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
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
    dummy_indexed_property_definer(p0, p1, p2) as u32
}

pub unsafe fn dummy_named_property_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    dummy_named_property_definer(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn dummy_named_property_definer(
    property: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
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
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
        info,
        rt::fn_address(
            dummy_indexed_property_setter_plain as unsafe fn(u32, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_indexed_property_setter(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn dummy_named_property_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_named_property_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn dummy_named_property_setter(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
        info,
        rt::fn_address(
            dummy_named_property_setter_plain as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_descriptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            dummy_indexed_property_descriptor_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_indexed_property_descriptor(p0, p1) as u32
}

pub unsafe fn dummy_named_property_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    dummy_named_property_descriptor(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn dummy_named_property_descriptor(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            dummy_named_property_descriptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Integer>, Integer>(
        info,
        rt::fn_address(
            dummy_indexed_property_query_plain as unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    dummy_indexed_property_query(p0, p1) as u32
}

pub unsafe fn dummy_named_property_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    dummy_named_property_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn dummy_named_property_query(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Integer>, Integer>(
        info,
        rt::fn_address(
            dummy_named_property_query_plain as unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_deleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
        info,
        rt::fn_address(
            dummy_indexed_property_deleter_plain as unsafe fn(u32, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_indexed_property_deleter(p0, p1) as u32
}

pub unsafe fn dummy_named_property_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    dummy_named_property_deleter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn dummy_named_property_deleter(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
        info,
        rt::fn_address(
            dummy_named_property_deleter_plain as unsafe fn(usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn dummy_indexed_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
    check_return_value::<PropertyCallbackInfo<Array>, Array>(
        info,
        rt::fn_address(dummy_indexed_property_enumerator as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
}

pub unsafe fn dummy_named_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
    check_return_value::<PropertyCallbackInfo<Array>, Array>(
        info,
        rt::fn_address(dummy_named_property_enumerator as unsafe fn(*const PropertyCallbackInfo<Array>)),
    );
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
}

pub static ECHO_NAMED_CALL_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn echo_named_property(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"data".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_value()
        )),
        c"v8_str(\"data\") ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *ECHO_NAMED_CALL_COUNT.p() = (*ECHO_NAMED_CALL_COUNT.p()).wrapping_add(1);
    ReturnValue::<Value>::set_local::<Name>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), name);
    Intercepted::Yes
}

pub unsafe fn echo_named_property_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    echo_named_property(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn interceptor_has_own_property_getter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    Intercepted::No
}

pub unsafe fn interceptor_has_own_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_has_own_property_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn interceptor_has_own_property_getter_gc(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    invoke_major_gc(CcTest::heap());
    Intercepted::No
}

pub unsafe fn interceptor_has_own_property_getter_gc_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_has_own_property_getter_gc(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn query_callback(property: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    let query_counter_int =
        get_data::<PropertyCallbackInfo<Integer>, i32, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    *query_counter_int = (*query_counter_int).wrapping_add(1);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Integer>::get_isolate(info));
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"prop_rw".as_ptr())) as *const Value,
        context,
        Local::<Value>::from_local_name(property),
    )) {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"prop_ro".as_ptr())) as *const Value,
        context,
        Local::<Value>::from_local_name(property),
    )) {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), READ_ONLY as i32);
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
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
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
    let mut config = NamedPropertyHandlerConfiguration::new(
        None,
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    config.query = Some(query_callback_plain);
    config.data = Local::<Data>::from_local_external(make_data(isolate, &raw mut query_counter as *mut rt::c_void));
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &raw const config,
    );
    let interceptor = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"interceptor".as_ptr())),
        Local::<Value>::from_local_object(interceptor),
    ));
    v8_run_bool(c"Object.defineProperties(interceptor.__proto__, {  proto_prop_rw: {configurable:true, writable:true, enumerable:true},  proto_prop_ro: {configurable:true, writable:false, enumerable:true},});".as_ptr());
    if interceptor_is_proto {
        v8_run_bool(c"var obj = Object.create(interceptor);".as_ptr());
    } else {
        v8_run_bool(c"var obj = interceptor;".as_ptr());
    }
    //
    // Perform operations on properties not intercepted by the interceptor.
    //

    query_counter = 0;
    check!(
        v8_run_bool(c"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;".as_ptr()),
        c"v8_run_bool(\"Object.getOwnPropertyDescriptor(obj, 'x') === undefined;\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'not_enum', {value: 17});".as_ptr());
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 17, enumerable: true, writable: true});".as_ptr());
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        v8_run_bool(c"obj.propertyIsEnumerable('enum');".as_ptr()),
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
        !v8_run_bool(c"obj.propertyIsEnumerable('not_enum');".as_ptr()),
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
    check!(v8_run_bool(c"obj.hasOwnProperty('enum');".as_ptr()), c"v8_run_bool(\"obj.hasOwnProperty('enum');\")");
    check!(
        v8_run_bool(c"obj.hasOwnProperty('not_enum');".as_ptr()),
        c"v8_run_bool(\"obj.hasOwnProperty('not_enum');\")"
    );
    if interceptor_is_object && masking {
        check_eq!(2, query_counter, c"2 == query_counter");
    } else {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(!v8_run_bool(c"obj.hasOwnProperty('x');".as_ptr()), c"!v8_run_bool(\"obj.hasOwnProperty('x');\")");
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    check!(
        !v8_run_bool(c"obj.propertyIsEnumerable('undef');".as_ptr()),
        c"!v8_run_bool(\"obj.propertyIsEnumerable('undef');\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"Object.defineProperty(obj, 'enum', {value: 42});".as_ptr());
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
    check!(!v8_run_bool(c"'x' in obj;".as_ptr()), c"!v8_run_bool(\"'x' in obj;\")");
    check_eq!(1, query_counter, c"1 == query_counter");
    //
    // Perform operations on properties intercepted by the interceptor.
    //

    // Attempt to store to interceptor's RW property should trigger query
    // and since there are no setter, the property should be added to the
    // object itself.
    query_counter = 0;
    check_eq_4!(
        interceptor_is_object,
        v8_run_bool(c"obj.hasOwnProperty('prop_rw');".as_ptr()),
        c"interceptor_is_object == v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")"
    );
    if interceptor_is_object {
        check_eq!(1, query_counter, c"1 == query_counter");
    }
    if interceptor_is_proto {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    query_counter = 0;
    v8_run_bool(c"obj.prop_rw = 44;".as_ptr());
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
    check!(v8_run_bool(c"obj.hasOwnProperty('prop_rw');".as_ptr()), c"v8_run_bool(\"obj.hasOwnProperty('prop_rw');\")");
    if interceptor_is_object && masking {
        check_eq!(1, query_counter, c"1 == query_counter");
    } else {
        check_eq!(0, query_counter, c"0 == query_counter");
    }
    // Attempt to store to interceptor's RO property should trigger query
    // and since it's RO the store shouldn't happen.

    query_counter = 0;
    v8_run_bool(c"obj.prop_ro = 44;".as_ptr());
    check_eq!(1, query_counter, c"1 == query_counter");
    query_counter = 0;
    check_eq_4!(
        interceptor_is_object,
        v8_run_bool(c"obj.hasOwnProperty('prop_ro');".as_ptr()),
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
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".as_ptr()),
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
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".as_ptr()),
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
    v8_run_bool(c"obj.proto_prop_rw = 44;".as_ptr());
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
        v8_run_bool(c"obj.hasOwnProperty('proto_prop_rw');".as_ptr()),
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
    v8_run_bool(c"obj.proto_prop_ro = 44;".as_ptr());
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
        !v8_run_bool(c"obj.hasOwnProperty('proto_prop_ro');".as_ptr()),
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
    RegisterThreadedTest::construct(
        REGISTER_QUERY_INTERCEPTOR.p(),
        Some(test_query_interceptor),
        c"QueryInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor() {
    CcTest::construct(
        REGISTER_TEST_QUERY_INTERCEPTOR.p(),
        Some(test_query_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_QUERY_INTERCEPTOR_NON_MASKING.p(),
        Some(test_query_interceptor_non_masking),
        c"QueryInterceptorNonMasking".as_ptr(),
    );
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_non_masking() {
    CcTest::construct(
        REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING.p(),
        Some(test_query_interceptor_non_masking),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorNonMasking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR_NON_MASKING.p());
}

pub unsafe fn test_query_interceptor_prototype() {
    test_query_interceptor_with_interceptor_is_proto(/* interceptor_is_prototype */ true, /* masking */ true);
}

pub static REGISTER_QUERY_INTERCEPTOR_PROTOTYPE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_query_interceptor_prototype() {
    RegisterThreadedTest::construct(
        REGISTER_QUERY_INTERCEPTOR_PROTOTYPE.p(),
        Some(test_query_interceptor_prototype),
        c"QueryInterceptorPrototype".as_ptr(),
    );
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_prototype() {
    CcTest::construct(
        REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE.p(),
        Some(test_query_interceptor_prototype),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorPrototype".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING.p(),
        Some(test_query_interceptor_prototype_non_masking),
        c"QueryInterceptorPrototypeNonMasking".as_ptr(),
    );
}

pub static REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_query_interceptor_prototype_non_masking() {
    CcTest::construct(
        REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING.p(),
        Some(test_query_interceptor_prototype_non_masking),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"QueryInterceptorPrototypeNonMasking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_QUERY_INTERCEPTOR_PROTOTYPE_NON_MASKING.p());
}

pub static GET_WAS_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static SET_WAS_CALLED: rt::Global<bool> = rt::Global::new(false);

pub static SET_WAS_CALLED_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn getter_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    getter_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn getter_callback(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *GET_WAS_CALLED.p() = true;
    Intercepted::No
}

pub unsafe fn setter_callback_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn setter_callback(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *SET_WAS_CALLED.p() = true;
    *SET_WAS_CALLED_COUNTER.p() = (*SET_WAS_CALLED_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn intercepting_setter_callback_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_setter_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn intercepting_setter_callback(
    property: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::Yes
}

/// Check that get callback is called in defineProperty with accessor descriptor.
pub unsafe fn test_definer_callback_accessor_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(getter_callback_plain),
            Some(setter_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    *GET_WAS_CALLED.p() = false;
    *SET_WAS_CALLED.p() = false;
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(
            c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".as_ptr(),
        )),
        LocalContext::local(env),
    ));
    check!(*GET_WAS_CALLED.p(), c"get_was_called");
    check!(!*SET_WAS_CALLED.p(), c"!set_was_called");
}

pub static REGISTER_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_definer_callback_accessor_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR.p(),
        Some(test_definer_callback_accessor_interceptor),
        c"DefinerCallbackAccessorInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_definer_callback_accessor_interceptor() {
    CcTest::construct(
        REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR.p(),
        Some(test_definer_callback_accessor_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DefinerCallbackAccessorInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DEFINER_CALLBACK_ACCESSOR_INTERCEPTOR.p());
}

/// Check that set callback is called for function declarations.
pub unsafe fn test_setter_callback_function_declaration_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(setter_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *SET_WAS_CALLED_COUNTER.p() = 0;
    // Declare function.
    let mut code = v8_str(c"function x() {return 42;}; x();".as_ptr());
    check_eq!(42, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(ctx, code, std::ptr::null_mut::<ScriptOrigin>()))), ctx))), ctx)), c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(1, *SET_WAS_CALLED_COUNTER.p(), c"1 == set_was_called_counter");
    // Redeclare function.
    code = v8_str(c"function x() {return 43;}; x();".as_ptr());
    check_eq!(43, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(ctx, code, std::ptr::null_mut::<ScriptOrigin>()))), ctx))), ctx)), c"43 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(2, *SET_WAS_CALLED_COUNTER.p(), c"2 == set_was_called_counter");
    // Redefine function.
    code = v8_str(c"x = function() {return 44;}; x();".as_ptr());
    check_eq!(44, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(ctx, code, std::ptr::null_mut::<ScriptOrigin>()))), ctx))), ctx)), c"44 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(3, *SET_WAS_CALLED_COUNTER.p(), c"3 == set_was_called_counter");
}

pub static REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_setter_callback_function_declaration_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p(),
        Some(test_setter_callback_function_declaration_interceptor),
        c"SetterCallbackFunctionDeclarationInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_setter_callback_function_declaration_interceptor() {
    CcTest::construct(
        REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p(),
        Some(test_setter_callback_function_declaration_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SetterCallbackFunctionDeclarationInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR.p());
}

pub static DESCRIPTOR_WAS_CALLED: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn property_descriptor_callback(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Intercept the callback and create some descriptor.
    *DESCRIPTOR_WAS_CALLED.p() = (*DESCRIPTOR_WAS_CALLED.p()).wrapping_add(1);
    let code: *const i8 = c"var desc = {value: 5};desc;".as_ptr();
    let descriptor = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(code)),
        Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
    ));
    ReturnValue::<Value>::set_local::<Value>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), descriptor);
    Intercepted::Yes
}

pub unsafe fn property_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    property_descriptor_callback(rt::same_bytes(p0), p1) as u32
}

/// Check that the descriptor callback is called on the global object.
pub unsafe fn test_descriptor_callback_on_global_object() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            Some(property_descriptor_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *DESCRIPTOR_WAS_CALLED.p() = 0;
    // Declare function.
    let code = v8_str(c"var x = 42; var desc = Object.getOwnPropertyDescriptor(this, 'x'); desc.value;".as_ptr());
    check_eq!(5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(ctx, code, std::ptr::null_mut::<ScriptOrigin>()))), ctx))), ctx)), c"5 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check_eq!(1, *DESCRIPTOR_WAS_CALLED.p(), c"1 == descriptor_was_called");
}

pub static REGISTER_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_descriptor_callback_on_global_object() {
    RegisterThreadedTest::construct(
        REGISTER_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT.p(),
        Some(test_descriptor_callback_on_global_object),
        c"DescriptorCallbackOnGlobalObject".as_ptr(),
    );
}

pub static REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_descriptor_callback_on_global_object() {
    CcTest::construct(
        REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT.p(),
        Some(test_descriptor_callback_on_global_object),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DescriptorCallbackOnGlobalObject".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DESCRIPTOR_CALLBACK_ON_GLOBAL_OBJECT.p());
}

pub unsafe fn query_callback_set_dont_delete_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_callback_set_dont_delete(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn query_callback_set_dont_delete(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), DONT_DELETE as i32);
    Intercepted::Yes
}

/// Regression for a Node.js test that fails in debug mode.
pub unsafe fn test_interceptor_function_redeclare_with_query_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(query_callback_set_dont_delete_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    // Declare and redeclare function.
    let code = v8_str(c"function x() {return 42;};function x() {return 43;};".as_ptr());
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            ctx,
            code,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        ctx,
    ));
}

pub static REGISTER_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_function_redeclare_with_query_callback() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p(),
        Some(test_interceptor_function_redeclare_with_query_callback),
        c"InterceptorFunctionRedeclareWithQueryCallback".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_function_redeclare_with_query_callback() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p(),
        Some(test_interceptor_function_redeclare_with_query_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorFunctionRedeclareWithQueryCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_FUNCTION_REDECLARE_WITH_QUERY_CALLBACK.p());
}

/// A lexical declaration must throw when the interceptor reports the property
/// as non-configurable (DONT_DELETE), per has_restricted_global_property checks in
/// https://tc39.es/ecma262/#sec-globaldeclarationinstantiation.
pub unsafe fn test_lexical_decl_throws_for_restricted_global_via_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(query_callback_set_dont_delete_plain),
            None,
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            property_handler_flags::HAS_DONT_DELETE_PROPERTY,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    let code = v8_str(c"let x;".as_ptr());
    check!(
        Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .is_empty(),
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
}

pub static REGISTER_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_lexical_decl_throws_for_restricted_global_via_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p(),
        Some(test_lexical_decl_throws_for_restricted_global_via_interceptor),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_lexical_decl_throws_for_restricted_global_via_interceptor() {
    CcTest::construct(
        REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p(),
        Some(test_lexical_decl_throws_for_restricted_global_via_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LexicalDeclThrowsForRestrictedGlobalViaInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEXICAL_DECL_THROWS_FOR_RESTRICTED_GLOBAL_VIA_INTERCEPTOR.p());
}

/// Without HAS_DONT_DELETE_PROPERTY, the interceptor is not consulted for
/// has_restricted_global_property and lexical declarations succeed.
pub unsafe fn test_lexical_decl_succeeds_without_restricted_global_flag() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(query_callback_set_dont_delete_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    let code = v8_str(c"let x;".as_ptr());
    check!(
        !Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .is_empty(),
        c"!v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
}

pub static REGISTER_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_lexical_decl_succeeds_without_restricted_global_flag() {
    RegisterThreadedTest::construct(
        REGISTER_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p(),
        Some(test_lexical_decl_succeeds_without_restricted_global_flag),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".as_ptr(),
    );
}

pub static REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_lexical_decl_succeeds_without_restricted_global_flag() {
    CcTest::construct(
        REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p(),
        Some(test_lexical_decl_succeeds_without_restricted_global_flag),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LexicalDeclSucceedsWithoutRestrictedGlobalFlag".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEXICAL_DECL_SUCCEEDS_WITHOUT_RESTRICTED_GLOBAL_FLAG.p());
}

/// Regression test for chromium bug 656648.
/// Do not crash on non-masking, intercepting setter callbacks.
pub unsafe fn test_non_masking_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(intercepting_setter_callback_plain),
            None,
            None,
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            property_handler_flags::NON_MASKING,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    let code = v8_str(c"function x() {return 43;};".as_ptr());
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
            ctx,
            code,
            std::ptr::null_mut::<ScriptOrigin>(),
        ))),
        ctx,
    ));
}

pub static REGISTER_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR.p(),
        Some(test_non_masking_interceptor),
        c"NonMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR.p(),
        Some(test_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR.p());
}

/// Check that function re-declarations throw if they are read-only.
pub unsafe fn test_setter_callback_function_declaration_interceptor_throw() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(setter_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *SET_WAS_CALLED.p() = false;
    let mut code = v8_str(
        c"function x() {return 42;};Object.defineProperty(this, 'x', {configurable: false, writable: false});x();"
            .as_ptr(),
    );
    check_eq!(42, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(ctx, code, std::ptr::null_mut::<ScriptOrigin>()))), ctx))), ctx)), c"42 == v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->Int32Value(ctx) .FromJust()");
    check!(*SET_WAS_CALLED.p(), c"set_was_called");
    rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
    *SET_WAS_CALLED.p() = false;
    // Redeclare function that is read-only.
    code = v8_str(c"function x() {return 43;};".as_ptr());
    check!(
        Script::run(
            Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                ctx,
                code,
                std::ptr::null_mut::<ScriptOrigin>()
            ))),
            ctx
        )
        .is_empty(),
        c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
    );
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(!*SET_WAS_CALLED.p(), c"!set_was_called");
}

pub static REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_setter_callback_function_declaration_interceptor_throw() {
    RegisterThreadedTest::construct(
        REGISTER_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p(),
        Some(test_setter_callback_function_declaration_interceptor_throw),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".as_ptr(),
    );
}

pub static REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_setter_callback_function_declaration_interceptor_throw() {
    CcTest::construct(
        REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p(),
        Some(test_setter_callback_function_declaration_interceptor_throw),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SetterCallbackFunctionDeclarationInterceptorThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SETTER_CALLBACK_FUNCTION_DECLARATION_INTERCEPTOR_THROW.p());
}

pub static GET_WAS_CALLED_IN_ORDER: rt::Global<bool> = rt::Global::new(false);

pub static DEFINE_WAS_CALLED_IN_ORDER: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn getter_callback_order_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    getter_callback_order(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn getter_callback_order(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *GET_WAS_CALLED_IN_ORDER.p() = true;
    check!(!*DEFINE_WAS_CALLED_IN_ORDER.p(), c"!define_was_called_in_order");
    ReturnValue::<Value>::set_local::<Name>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), property);
    Intercepted::Yes
}

pub unsafe fn definer_callback_order_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    definer_callback_order(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn definer_callback_order(
    property: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    // Get called before define_property because we query the descriptor first.
    check!(*GET_WAS_CALLED_IN_ORDER.p(), c"get_was_called_in_order");
    *DEFINE_WAS_CALLED_IN_ORDER.p() = true;
    Intercepted::No
}

/// Check that getter callback is called before definer callback.
pub unsafe fn test_definer_callback_get_and_define() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            Some(getter_callback_order_plain),
            Some(setter_callback_plain),
            None,
            None,
            None,
            Some(definer_callback_order_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    check!(!*GET_WAS_CALLED_IN_ORDER.p(), c"!get_was_called_in_order");
    check!(!*DEFINE_WAS_CALLED_IN_ORDER.p(), c"!define_was_called_in_order");
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(
            c"Object.defineProperty(obj, 'x', {set: function() {return 17;}});".as_ptr(),
        )),
        LocalContext::local(env),
    ));
    check!(*GET_WAS_CALLED_IN_ORDER.p(), c"get_was_called_in_order");
    check!(*DEFINE_WAS_CALLED_IN_ORDER.p(), c"define_was_called_in_order");
}

pub static REGISTER_DEFINER_CALLBACK_GET_AND_DEFINE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_definer_callback_get_and_define() {
    RegisterThreadedTest::construct(
        REGISTER_DEFINER_CALLBACK_GET_AND_DEFINE.p(),
        Some(test_definer_callback_get_and_define),
        c"DefinerCallbackGetAndDefine".as_ptr(),
    );
}

pub static REGISTER_TEST_DEFINER_CALLBACK_GET_AND_DEFINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_definer_callback_get_and_define() {
    CcTest::construct(
        REGISTER_TEST_DEFINER_CALLBACK_GET_AND_DEFINE.p(),
        Some(test_definer_callback_get_and_define),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"DefinerCallbackGetAndDefine".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    return_undefined_getter_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn return_undefined_getter_callback(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    if *CONTEXT_IS_DONE.p() {
        *GETTER_CALLBACK_WAS_CALLED.p() = true;
        ReturnValue::<Value>::set_undefined(&mut PropertyCallbackInfo::<Value>::get_return_value(info));
        return Intercepted::Yes;
    }
    Intercepted::No
}

/// Check that an interceptor is not invoked during ES6 style definitions inside
/// an object literal.
pub unsafe fn test_in_object_literal_definition_with_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Set up a context in which all global object definitions are intercepted.
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    let object_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::new(
            Some(return_undefined_getter_callback_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    *CONTEXT_IS_DONE.p() = true;
    // The interceptor returns undefined for any global object,
    // so setting a property on an object should throw.
    let mut code = v8_str(c"var o = {}; o.x = 5".as_ptr());
    {
        *GETTER_CALLBACK_WAS_CALLED.p() = false;
        rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
        check!(
            Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>()
                ))),
                ctx
            )
            .is_empty(),
            c"v8::Script::Compile(ctx, code).ToLocalChecked()->Run(ctx).IsEmpty()"
        );
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(*GETTER_CALLBACK_WAS_CALLED.p(), c"getter_callback_was_called");
    }
    // Defining a property in the object literal should not throw
    // because the interceptor is not invoked.
    {
        *GETTER_CALLBACK_WAS_CALLED.p() = false;
        rt::object!(try_catch = TryCatch::construct(CcTest::isolate()));
        code = v8_str(c"var l = {x: 5};".as_ptr());
        check!(
            Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                    ctx,
                    code,
                    std::ptr::null_mut::<ScriptOrigin>()
                ))),
                ctx
            )))),
            c"v8::Script::Compile(ctx, code) .ToLocalChecked() ->Run(ctx) .ToLocalChecked() ->IsUndefined()"
        );
        check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
        check!(!*GETTER_CALLBACK_WAS_CALLED.p(), c"!getter_callback_was_called");
    }
}

pub static REGISTER_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_in_object_literal_definition_with_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p(),
        Some(test_in_object_literal_definition_with_interceptor),
        c"InObjectLiteralDefinitionWithInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_in_object_literal_definition_with_interceptor() {
    CcTest::construct(
        REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p(),
        Some(test_in_object_literal_definition_with_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InObjectLiteralDefinitionWithInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IN_OBJECT_LITERAL_DEFINITION_WITH_INTERCEPTOR.p());
}

pub unsafe fn test_interceptor_has_own_property() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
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
    let instance_templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const fun_templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_has_own_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"constructor".as_ptr())),
        Local::<Value>::from_local_function(function),
    ));
    let mut value = compile_run_str(c"var o = new constructor();o.hasOwnProperty('ostehaps');".as_ptr());
    check!(!Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"!value->BooleanValue(isolate)");
    value = compile_run_str(c"o.ostehaps = 42;o.hasOwnProperty('ostehaps');".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var p = new constructor();p.hasOwnProperty('ostehaps');".as_ptr());
    check!(!Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"!value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_own_property() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY.p(),
        Some(test_interceptor_has_own_property),
        c"InterceptorHasOwnProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_own_property() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY.p(),
        Some(test_interceptor_has_own_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY.p());
}

pub unsafe fn test_interceptor_has_own_property_causing_gc() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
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
    let instance_templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const fun_templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_has_own_property_getter_gc_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"constructor".as_ptr())),
        Local::<Value>::from_local_function(function),
    ));
    // Let's first make some stuff so we can be sure to get a good GC.
    compile_run_str(c"function makestr(size) {  switch (size) {    case 1: return 'f';    case 2: return 'fo';    case 3: return 'foo';  }  return makestr(size >> 1) + makestr((size + 1) >> 1);}var x = makestr(12345);x = makestr(31415);x = makestr(23456);".as_ptr());
    let value = compile_run_str(
        c"var o = new constructor();o.__proto__ = new String(x);o.hasOwnProperty('ostehaps');".as_ptr(),
    );
    check!(!Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"!value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_own_property_causing_gc() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC.p(),
        Some(test_interceptor_has_own_property_causing_gc),
        c"InterceptorHasOwnPropertyCausingGC".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_own_property_causing_gc() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_OWN_PROPERTY_CAUSING_GC.p(),
        Some(test_interceptor_has_own_property_causing_gc),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasOwnPropertyCausingGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    source: *const i8,
    mut expected: optional<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    // deleter
    // enumerator
    // descriptor
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
            getter,
            setter,
            query,
            None,
            None,
            definer,
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            flags,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(source);
    if expected.to_bool() {
        check_eq!(
            *optional::<i32>::deref_mut(&raw mut expected),
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const value),
                LocalContext::local(context)
            )),
            c"*expected == value->Int32Value(context.local()).FromJust()"
        );
    } else {
        check!(value.base.base.is_empty(), c"value.IsEmpty()");
    }
}

pub unsafe fn check_interceptor_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    source: *const i8,
    expected: optional<i32>,
) {
    check_interceptor_ic_fn(getter, None, query, None, property_handler_flags::NONE, source, expected);
}

pub unsafe fn check_interceptor_load_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    source: *const i8,
    expected: i32,
) {
    check_interceptor_ic_fn(
        getter,
        None,
        None,
        None,
        property_handler_flags::NONE,
        source,
        optional::<i32>::from_v_ref(expected),
    );
}

pub unsafe fn interceptor_load_ic_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, PropertyCallbackInfo::<Value>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    let context = Isolate::get_current_context(isolate);
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"data".as_ptr())) as *const Value,
            context,
            PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_value()
        )),
        c"v8_str(\"data\") ->Equals(context, info.DataV2().As<v8::Value>()) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            context,
            Local::<Value>::from_local_name(name)
        )),
        c"v8_str(\"x\")->Equals(context, name).FromJust()"
    );
    ReturnValue::<Value>::set_local::<Integer>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        Integer::make(isolate, 42),
    );
    Intercepted::Yes
}

pub unsafe fn interceptor_load_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_ic_getter(rt::same_bytes(p0), p1) as u32
}

/// This test should hit the load IC for the interceptor case.
pub unsafe fn test_interceptor_load_ic() {
    check_interceptor_load_ic(
        Some(interceptor_load_ic_getter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x;}".as_ptr(),
        42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC.p(),
        Some(test_interceptor_load_ic),
        c"InterceptorLoadIC".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC.p(),
        Some(test_interceptor_load_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC.p());
}

// Below go several tests which verify that JITing for various
// configurations of interceptor and explicit fields works fine
// (those cases are special cased to get better performance).

pub unsafe fn interceptor_load_xic_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local_name(name),
    )) {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_load_xic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_xic_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn interceptor_load_xic_getter_with_side_effects(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // TODO(ishell): figure out what is the test supposed to do regarding
    // producing side effects but claiming that the interceptor hasn't
    // intercepted the operation. Is it about restarting the lookup iterator?
    ApiTestFuzzer::fuzz();
    compile_run_str(c"interceptor_getter_side_effect()".as_ptr());
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local_name(name),
    )) {
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 42);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_load_xic_getter_with_side_effects_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    interceptor_load_xic_getter_with_side_effects(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_interceptor_load_ic_with_field_on_holder() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y;}".as_ptr(),
        239,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_field_on_holder() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER.p(),
        Some(test_interceptor_load_ic_with_field_on_holder),
        c"InterceptorLoadICWithFieldOnHolder".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_field_on_holder() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER.p(),
        Some(test_interceptor_load_ic_with_field_on_holder),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithFieldOnHolder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_FIELD_ON_HOLDER.p());
}

pub unsafe fn test_interceptor_load_ic_with_substituted_proto() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.__proto__ = { 'y': 239 };for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".as_ptr(),
        239 + 42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_substituted_proto() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO.p(),
        Some(test_interceptor_load_ic_with_substituted_proto),
        c"InterceptorLoadICWithSubstitutedProto".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_substituted_proto() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO.p(),
        Some(test_interceptor_load_ic_with_substituted_proto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithSubstitutedProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_SUBSTITUTED_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_with_property_on_proto() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;o.__proto__.y = 239;for (var i = 0; i < 1000; i++) {  result = o.y + o.x;}".as_ptr(),
        239 + 42,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_property_on_proto() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO.p(),
        Some(test_interceptor_load_ic_with_property_on_proto),
        c"InterceptorLoadICWithPropertyOnProto".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_property_on_proto() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO.p(),
        Some(test_interceptor_load_ic_with_property_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithPropertyOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_PROPERTY_ON_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_undefined() {
    check_interceptor_load_ic(
        Some(interceptor_load_xic_getter_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  result = (o.y == undefined) ? 239 : 42;}".as_ptr(),
        239,
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_UNDEFINED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_undefined() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_UNDEFINED.p(),
        Some(test_interceptor_load_ic_undefined),
        c"InterceptorLoadICUndefined".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_undefined() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED.p(),
        Some(test_interceptor_load_ic_undefined),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICUndefined".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_UNDEFINED.p());
}

pub unsafe fn test_interceptor_load_ic_with_override() {
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 1000;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 1000; i++) {  result = snd.x;}result + result1".as_ptr(), 239 + 42);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_override() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE.p(),
        Some(test_interceptor_load_ic_with_override),
        c"InterceptorLoadICWithOverride".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_override() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE.p(),
        Some(test_interceptor_load_ic_with_override),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithOverride".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_OVERRIDE.p());
}

/// Test the case when we stored field into
/// a stub, but interceptor produced value on its own.
pub unsafe fn test_interceptor_load_ic_field_not_needed() {
    // Now it should be ICed and keep a reference to x defined on proto
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"proto = new Object();o.__proto__ = proto;proto.x = 239;for (var i = 0; i < 1000; i++) {  o.x;}var result = 0;for (var i = 0; i < 1000; i++) {  result += o.x;}result;".as_ptr(), 42 * 1000);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_field_not_needed() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED.p(),
        Some(test_interceptor_load_ic_field_not_needed),
        c"InterceptorLoadICFieldNotNeeded".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_field_not_needed() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED.p(),
        Some(test_interceptor_load_ic_field_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICFieldNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_FIELD_NOT_NEEDED.p());
}

/// Test the case when we stored field into
/// a stub, but it got invalidated later on.
pub unsafe fn test_interceptor_load_ic_invalidated_field() {
    // Now it should be ICed and keep a reference to y defined on proto2
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = 239;for (var i = 0; i < 1000; i++) {  o.y;}proto1.y = 42;var result = 0;for (var i = 0; i < 1000; i++) {  result += o.y;}result;".as_ptr(), 42 * 1000);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_field() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD.p(),
        Some(test_interceptor_load_ic_invalidated_field),
        c"InterceptorLoadICInvalidatedField".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_field() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD.p(),
        Some(test_interceptor_load_ic_invalidated_field),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedField".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD.p());
}

pub static INTERCEPTOR_LOAD_NOT_HANDLED_CALLS: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_load_not_handled(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p() = (*INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn interceptor_load_not_handled_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_not_handled(rt::same_bytes(p0), p1) as u32
}

/// Test how post-interceptor lookups are done in the non-cacheable
/// case: the interceptor should not be invoked during this lookup.
pub unsafe fn test_interceptor_load_ic_post_interceptor() {
    *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p() = 0;
    check_interceptor_load_ic(Some(interceptor_load_not_handled_plain), c"receiver = new Object();receiver.__proto__ = o;proto = new Object();/* Make proto a slow-case object. */for (var i = 0; i < 1000; i++) {  proto[\"xxxxxxxx\" + i] = [];}proto.x = 17;o.__proto__ = proto;var result = 0;for (var i = 0; i < 1000; i++) {  result += receiver.x;}result;".as_ptr(), 17 * 1000);
    check_eq!(1000, *INTERCEPTOR_LOAD_NOT_HANDLED_CALLS.p(), c"1000 == interceptor_load_not_handled_calls");
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_post_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_post_interceptor),
        c"InterceptorLoadICPostInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_post_interceptor() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_POST_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_post_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICPostInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    check_interceptor_load_ic(Some(interceptor_load_xic_getter_plain), c"o.__proto__ = this;this.__proto__.y = 239;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result;".as_ptr(), 42 * 10);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_field_via_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p(),
        Some(test_interceptor_load_ic_invalidated_field_via_global),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_field_via_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p(),
        Some(test_interceptor_load_ic_invalidated_field_via_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedFieldViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_FIELD_VIA_GLOBAL.p());
}

pub unsafe fn set_on_holder(name: Local<Name>, value: Local<Value>, info: *const PropertyCallbackInfo<Boolean>) {
    Maybe::<bool>::from_just_mut(&mut Object::create_data_property(
        Local::<Object>::arrow(&PropertyCallbackInfo::<Boolean>::holder(info)),
        Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info)),
        name,
        value,
    ));
}

pub unsafe fn set_on_holder_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) {
    set_on_holder(rt::same_bytes(p0), rt::same_bytes(p1), p2)
}

pub unsafe fn test_interceptor_load_ic_with_callback_on_holder() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value = compile_run_str(c"var result = 0;for (var i = 0; i < 7; i++) {  result = o.y;}".as_ptr());
    check_eq!(
        239,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 == value->Int32Value(context.local()).FromJust()"
    );
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value =
        compile_run_str(c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.y;}".as_ptr());
    check_eq!(
        239,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_callback_on_holder() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p(),
        Some(test_interceptor_load_ic_with_callback_on_holder),
        c"InterceptorLoadICWithCallbackOnHolder".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_callback_on_holder() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p(),
        Some(test_interceptor_load_ic_with_callback_on_holder),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithCallbackOnHolder".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_HOLDER.p());
}

pub unsafe fn test_interceptor_load_ic_with_callback_on_proto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let templ_p = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"p".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Check the case when receiver and interceptor's holder
    // are the same objects.
    let mut value =
        compile_run_str(c"o.__proto__ = p;var result = 0;for (var i = 0; i < 7; i++) {  result = o.x + o.y;}".as_ptr());
    check_eq!(
        239 + 42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
    // Check the case when interceptor's holder is in proto chain
    // of receiver.
    value = compile_run_str(
        c"r = { __proto__: o };var result = 0;for (var i = 0; i < 7; i++) {  result = r.x + r.y;}".as_ptr(),
    );
    check_eq!(
        239 + 42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_with_callback_on_proto() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO.p(),
        Some(test_interceptor_load_ic_with_callback_on_proto),
        c"InterceptorLoadICWithCallbackOnProto".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_with_callback_on_proto() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO.p(),
        Some(test_interceptor_load_ic_with_callback_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICWithCallbackOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_WITH_CALLBACK_ON_PROTO.p());
}

pub unsafe fn test_interceptor_load_ic_for_callback_with_override() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(c"fst = new Object();  fst.__proto__ = o;snd = new Object();  snd.__proto__ = fst;var result1 = 0;for (var i = 0; i < 7;  i++) {  result1 = snd.x;}fst.x = 239;var result = 0;for (var i = 0; i < 7; i++) {  result = snd.x;}result + result1".as_ptr());
    check_eq!(
        239 + 42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_for_callback_with_override() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p(),
        Some(test_interceptor_load_ic_for_callback_with_override),
        c"InterceptorLoadICForCallbackWithOverride".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_for_callback_with_override() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p(),
        Some(test_interceptor_load_ic_for_callback_with_override),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICForCallbackWithOverride".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_FOR_CALLBACK_WITH_OVERRIDE.p());
}

/// Test the case when we stored callback into
/// a stub, but interceptor produced value on its own.
pub unsafe fn test_interceptor_load_ic_callback_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let templ_p = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        None,
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"p".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to x defined on p
    let value = compile_run_str(c"o.__proto__ = p;for (var i = 0; i < 7; i++) {  o.x;}var result = 0;for (var i = 0; i < 7; i++) {  result += o.x;}result".as_ptr());
    check_eq!(
        42 * 7,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_callback_not_needed() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED.p(),
        Some(test_interceptor_load_ic_callback_not_needed),
        c"InterceptorLoadICCallbackNotNeeded".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_callback_not_needed() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED.p(),
        Some(test_interceptor_load_ic_callback_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICCallbackNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_CALLBACK_NOT_NEEDED.p());
}

/// Test the case when we stored callback into
/// a stub, but it got invalidated later on.
pub unsafe fn test_interceptor_load_ic_invalidated_callback() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let templ_p = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        Some(set_on_holder_plain),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"p".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to y defined on p
    let value = compile_run_str(c"inbetween = new Object();o.__proto__ = inbetween;inbetween.__proto__ = p;for (var i = 0; i < 10; i++) {  o.y;}inbetween.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".as_ptr());
    check_eq!(
        42 * 10,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_callback() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK.p(),
        Some(test_interceptor_load_ic_invalidated_callback),
        c"InterceptorLoadICInvalidatedCallback".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_callback() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK.p(),
        Some(test_interceptor_load_ic_invalidated_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let templ_p = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const templ_p) as *mut Template,
        Local::<Name>::from_local(v8_str(c"y".as_ptr())),
        Some(return239_callback_plain),
        Some(set_on_holder_plain),
        Local::<Data>::new(),
        NONE,
        SideEffectType::HasSideEffect,
        SideEffectType::HasSideEffect,
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"p".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_p),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to y defined on p
    let value = compile_run_str(c"o.__proto__ = this;this.__proto__ = p;for (var i = 0; i < 10; i++) {  if (o.y != 239) throw 'oops: ' + o.y;}this.y = 42;var result = 0;for (var i = 0; i < 10; i++) {  result += o.y;}result".as_ptr());
    check_eq!(
        42 * 10,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_invalidated_callback_via_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p(),
        Some(test_interceptor_load_ic_invalidated_callback_via_global),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_invalidated_callback_via_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p(),
        Some(test_interceptor_load_ic_invalidated_callback_via_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICInvalidatedCallbackViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_INVALIDATED_CALLBACK_VIA_GLOBAL.p());
}

/// Test load of a non-existing global when a global object has an interceptor.
pub unsafe fn interceptor_load_global_ic_global_with_interceptor(masking: bool) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(empty_interceptor_getter_plain),
        Some(empty_interceptor_setter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const templ_global), &raw const config);
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            templ_global,
            Local::<Value>::new()
        )
    );
    let global_proxy = Utils::open_direct_handle::<Object, JSReceiver>(Context::global(LocalContext::arrow(context)));
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = DirectHandle::<JSGlobalObject>::with_object(
        cast::<TaggedJSPrototype, Tagged<JSGlobalObject>, JSGlobalObject, Union<JSReceiver, Null>>(Map::prototype(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow(),
        )),
        CcTest::i_isolate(),
    );
    check!(
        Map::has_named_interceptor(HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject).arrow()),
        c"global->map()->has_named_interceptor()"
    );
    let mut value = compile_run_str(c"var f = function() {   try {    x1;  } catch(e) {  }  return typeof x1 === 'undefined';};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var f = function() {   try {    x2;    return false;  } catch(e) {    return true;  }};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    value = compile_run_str(c"var f = function() {   try {    typeof(x3);    return true;  } catch(e) {    return false;  }};for (var i = 0; i < 10; i++) {  f();};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
}

pub unsafe fn test_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    let masking = false;
    interceptor_load_global_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_global_ic_global_with_non_masking_interceptor),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_global_ic_global_with_non_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_global_ic_global_with_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadGlobalICGlobalWithNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_global_ic_global_with_masking_interceptor),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_global_ic_global_with_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_global_ic_global_with_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadGlobalICGlobalWithMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_GLOBAL_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p());
}

/// Test load of a non-existing global through prototype chain when a global
/// object has an interceptor.
pub unsafe fn interceptor_load_ic_global_with_interceptor(masking: bool) {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut config = NamedPropertyHandlerConfiguration::new(
        Some(generic_interceptor_getter_plain),
        Some(generic_interceptor_setter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    if !masking {
        config.flags = property_handler_flags::NON_MASKING;
    }
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const templ_global), &raw const config);
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            templ_global,
            Local::<Value>::new()
        )
    );
    let global_proxy = Utils::open_direct_handle::<Object, JSReceiver>(Context::global(LocalContext::arrow(context)));
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = DirectHandle::<JSGlobalObject>::with_object(
        cast::<TaggedJSPrototype, Tagged<JSGlobalObject>, JSGlobalObject, Union<JSReceiver, Null>>(Map::prototype(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow(),
        )),
        CcTest::i_isolate(),
    );
    check!(
        Map::has_named_interceptor(HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject).arrow()),
        c"global->map()->has_named_interceptor()"
    );
    expect_int32(c"(function() {  var f = function(obj) {     return obj.$foo;  };  this._str_$foo = 42;  var obj = { __proto__: this };  for (var i = 0; i < 1500; i++) obj['p' + i] = 0;  /* Ensure that |obj| is in dictionary mode. */  if (%HasFastProperties(obj)) return -1;  for (var i = 0; i < 3; i++) {    f(obj);  };  return f(obj);})();".as_ptr(), 42);
}

pub unsafe fn test_interceptor_load_ic_global_with_non_masking_interceptor() {
    let masking = false;
    interceptor_load_ic_global_with_interceptor(masking);
}

pub static REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_load_ic_global_with_non_masking_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_global_with_non_masking_interceptor),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_global_with_non_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_NON_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_global_with_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICGlobalWithNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_global_with_masking_interceptor),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_load_ic_global_with_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p(),
        Some(test_interceptor_load_ic_global_with_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorLoadICGlobalWithMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_LOAD_IC_GLOBAL_WITH_MASKING_INTERCEPTOR.p());
}

pub unsafe fn interceptor_load_ic_getter0(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local_name(name)
        )),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 0);
    Intercepted::Yes
}

pub unsafe fn interceptor_load_ic_getter0_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_load_ic_getter0(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_interceptor_returning_zero() {
    check_interceptor_load_ic(Some(interceptor_load_ic_getter0_plain), c"o.x == undefined ? 1 : 0".as_ptr(), 0);
}

pub static REGISTER_INTERCEPTOR_RETURNING_ZERO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_returning_zero() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_RETURNING_ZERO.p(),
        Some(test_interceptor_returning_zero),
        c"InterceptorReturningZero".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_returning_zero() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO.p(),
        Some(test_interceptor_returning_zero),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorReturningZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_RETURNING_ZERO.p());
}

pub unsafe fn has_ic_query<TKey: Copy, const ATTRIBUTE: u32, const N: i32>(
    name: TKey,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, PropertyCallbackInfo::<Integer>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), N);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_plain_u32_absent(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<u32, 64, 64>(p0, p1) as u32
}

pub unsafe fn has_ic_query_plain_u32_none(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<u32, 0, 0>(p0, p1) as u32
}

pub unsafe fn has_ic_query_plain_name_absent(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<Local<Name>, 64, 64>(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn has_ic_query_plain_name_none(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query::<Local<Name>, 0, 0>(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn has_ic_query_toggle<TKey: Copy>(name: TKey, info: *const PropertyCallbackInfo<Integer>) -> Intercepted
where
    TKey: IsAbsent,
{
    *<TKey as IsAbsent>::value().p() = !*<TKey as IsAbsent>::value().p();
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, PropertyCallbackInfo::<Integer>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    if !*<TKey as IsAbsent>::value().p() {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_toggle_plain_u32(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_toggle::<u32>(p0, p1) as u32
}

pub unsafe fn has_ic_query_toggle_plain_name(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_toggle::<Local<Name>>(rt::same_bytes(p0), p1) as u32
}

pub static IS_ABSENT_U32: rt::Global<bool> = rt::Global::new(false);

pub static IS_ABSENT_NAME: rt::Global<bool> = rt::Global::new(false);

pub trait IsAbsent: Sized {
    unsafe fn value() -> &'static rt::Global<bool>;
}

impl IsAbsent for u32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Global<bool> { &IS_ABSENT_U32 }
}

impl IsAbsent for Local<Name> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Global<bool> { &IS_ABSENT_NAME }
}

pub unsafe fn has_ic_query_side_effect<const ATTRIBUTE: u32, const N: i32>(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    if ATTRIBUTE != ABSENT {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
    }
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, PropertyCallbackInfo::<Integer>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    compile_run_str(c"interceptor_query_side_effect()".as_ptr());
    if ATTRIBUTE != ABSENT {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), N);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn has_ic_query_side_effect_plain_absent(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_side_effect::<64, 64>(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn has_ic_query_side_effect_plain_none(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    has_ic_query_side_effect::<0, 0>(rt::same_bytes(p0), p1) as u32
}

pub static NAMED_QUERY_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn named_query_callback(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    *NAMED_QUERY_COUNTER.p() = (*NAMED_QUERY_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn named_query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    named_query_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_interceptor_has_ic() {
    *NAMED_QUERY_COUNTER.p() = 0;
    check_interceptor_ic(
        None,
        Some(named_query_callback_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  'x' in o;}".as_ptr(),
        optional::<i32>::from_v(0),
    );
    check_eq!(1000, *NAMED_QUERY_COUNTER.p(), c"1000 == named_query_counter");
}

pub static REGISTER_INTERCEPTOR_HAS_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC.p(),
        Some(test_interceptor_has_ic),
        c"InterceptorHasIC".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC.p(),
        Some(test_interceptor_has_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC.p());
}

pub unsafe fn test_interceptor_has_ic_query_absent() {
    check_interceptor_ic(
        None,
        Some(has_ic_query_plain_name_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        optional::<i32>::from_v(0),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_absent() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p(),
        Some(test_interceptor_has_ic_query_absent),
        c"InterceptorHasICQueryAbsent".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_absent() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p(),
        Some(test_interceptor_has_ic_query_absent),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p());
}

pub unsafe fn test_interceptor_has_ic_query_none() {
    check_interceptor_ic(
        None,
        Some(has_ic_query_plain_name_none),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        optional::<i32>::from_v(1000),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_none() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC_QUERY_NONE.p(),
        Some(test_interceptor_has_ic_query_none),
        c"InterceptorHasICQueryNone".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_none() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE.p(),
        Some(test_interceptor_has_ic_query_none),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryNone".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_NONE.p());
}

pub unsafe fn test_interceptor_has_ic_getter() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        optional::<i32>::from_v(1000),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_getter() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC_GETTER.p(),
        Some(test_interceptor_has_ic_getter),
        c"InterceptorHasICGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_getter() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER.p(),
        Some(test_interceptor_has_ic_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_GETTER.p());
}

pub unsafe fn test_interceptor_has_ic_query_getter() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        Some(has_ic_query_plain_name_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        optional::<i32>::from_v(0),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_getter() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC_QUERY_GETTER.p(),
        Some(test_interceptor_has_ic_query_getter),
        c"InterceptorHasICQueryGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_getter() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER.p(),
        Some(test_interceptor_has_ic_query_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_GETTER.p());
}

pub unsafe fn test_interceptor_has_ic_query_toggle() {
    check_interceptor_ic(
        Some(interceptor_load_ic_getter_plain),
        Some(has_ic_query_toggle_plain_name),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if ('x' in o) ++result;}".as_ptr(),
        optional::<i32>::from_v(500),
    );
}

pub static REGISTER_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_has_ic_query_toggle() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p(),
        Some(test_interceptor_has_ic_query_toggle),
        c"InterceptorHasICQueryToggle".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_has_ic_query_toggle() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p(),
        Some(test_interceptor_has_ic_query_toggle),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorHasICQueryToggle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p());
}

pub unsafe fn test_interceptor_store_ic_with_side_effectful_callbacks1() {
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_side_effect_plain_none), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".as_ptr(), optional::<i32>::from_v(19));
}

pub static REGISTER_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic_with_side_effectful_callbacks1() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p(),
        Some(test_interceptor_store_ic_with_side_effectful_callbacks1),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic_with_side_effectful_callbacks1() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p(),
        Some(test_interceptor_store_ic_with_side_effectful_callbacks1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p());
}

pub unsafe fn test_crash_interceptor_store_ic_with_side_effectful_callbacks1() {
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_side_effect_plain_absent), c"let r;let inside_side_effect = false;let interceptor_query_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.x = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.x = i;}".as_ptr(), optional::<i32>::from_v(19));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_store_ic_with_side_effectful_callbacks1() {
    CcTest::construct(
        REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p(),
        Some(test_crash_interceptor_store_ic_with_side_effectful_callbacks1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS1.p());
}

pub unsafe fn test_crash_interceptor_store_ic_with_side_effectful_callbacks2() {
    check_interceptor_ic(Some(interceptor_load_xic_getter_with_side_effects_plain), /* query callback is not provided */ None, c"let r;let inside_side_effect = false;let interceptor_getter_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    r.y = 153;    inside_side_effect = false;  }};for (var i = 0; i < 20; i++) {  r = { __proto__: o };  r.y = i;}".as_ptr(), optional::<i32>::from_v(19));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_store_ic_with_side_effectful_callbacks2() {
    CcTest::construct(
        REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2.p(),
        Some(test_crash_interceptor_store_ic_with_side_effectful_callbacks2),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorStoreICWithSideEffectfulCallbacks2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_STORE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS2.p());
}

pub unsafe fn test_interceptor_define_ic_with_side_effectful_callbacks() {
    // Accept the request.
    check_interceptor_ic_fn(Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain), Some(empty_interceptor_query_plain), Some(empty_interceptor_definer_with_side_effect_plain), property_handler_flags::NON_MASKING, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return true;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".as_ptr(), optional::<i32>::from_v(153));
}

pub static REGISTER_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_define_ic_with_side_effectful_callbacks() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p(),
        Some(test_interceptor_define_ic_with_side_effectful_callbacks),
        c"InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_define_ic_with_side_effectful_callbacks() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p(),
        Some(test_interceptor_define_ic_with_side_effectful_callbacks),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p());
}

pub unsafe fn test_crash_interceptor_define_ic_with_side_effectful_callbacks() {
    // Decline the request.
    check_interceptor_ic_fn(Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain), Some(empty_interceptor_query_plain), Some(empty_interceptor_definer_with_side_effect_plain), property_handler_flags::NON_MASKING, c"let inside_side_effect = false;let interceptor_definer_side_effect = function() {  if (!inside_side_effect) {    inside_side_effect = true;    o.y = 153;    inside_side_effect = false;  }  return null;};class Base {  constructor(arg) {    return arg;  }}class ClassWithField extends Base {  y = (() => {    return 42;  })();  constructor(arg) {    super(arg);  }}new ClassWithField(o);o.y".as_ptr(), optional::<i32>::from_v(42));
}

pub static REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_crash_interceptor_define_ic_with_side_effectful_callbacks() {
    CcTest::construct(
        REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p(),
        Some(test_crash_interceptor_define_ic_with_side_effectful_callbacks),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Crash_InterceptorDefineICWithSideEffectfulCallbacks".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_CRASH_INTERCEPTOR_DEFINE_IC_WITH_SIDE_EFFECTFUL_CALLBACKS.p());
}

pub unsafe fn interceptor_store_ic_setter(
    key: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            context,
            Local::<Value>::from_local_name(key)
        )),
        c"v8_str(\"x\")->Equals(context, key).FromJust()"
    );
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const value), context)),
        c"42 == value->Int32Value(context).FromJust()"
    );
    Intercepted::Yes
}

pub unsafe fn interceptor_store_ic_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    interceptor_store_ic_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

/// This test should hit the store IC for the interceptor case.
pub unsafe fn test_interceptor_store_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_ic_getter_plain),
            Some(interceptor_store_ic_setter_plain),
            None,
            None,
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"for (var i = 0; i < 1000; i++) {  o.x = 42;}".as_ptr());
}

pub static REGISTER_INTERCEPTOR_STORE_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_STORE_IC.p(),
        Some(test_interceptor_store_ic),
        c"InterceptorStoreIC".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_STORE_IC.p(),
        Some(test_interceptor_store_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC.p());
}

pub unsafe fn test_interceptor_store_ic_with_no_setter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(c"for (var i = 0; i < 1000; i++) {  o.y = 239;}42 + o.y".as_ptr());
    check_eq!(
        239 + 42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 + 42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_STORE_IC_WITH_NO_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_store_ic_with_no_setter() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_STORE_IC_WITH_NO_SETTER.p(),
        Some(test_interceptor_store_ic_with_no_setter),
        c"InterceptorStoreICWithNoSetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_store_ic_with_no_setter() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER.p(),
        Some(test_interceptor_store_ic_with_no_setter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorStoreICWithNoSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_STORE_IC_WITH_NO_SETTER.p());
}

pub unsafe fn test_empty_interceptor_does_not_shadow_read_only_property() {
    // Interceptor should not shadow readonly property 'x' on the prototype, and
    // attempt to store to 'x' must throw.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;  } catch (e) {    result++;  }}result".as_ptr(), optional::<i32>::from_v(20));
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_read_only_property() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p(),
        Some(test_empty_interceptor_does_not_shadow_read_only_property),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_read_only_property() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p(),
        Some(test_empty_interceptor_does_not_shadow_read_only_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowReadOnlyProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_READ_ONLY_PROPERTY.p());
}

pub unsafe fn test_interceptor_shadows_read_only_property() {
    // Interceptor claims that it has a writable property 'x', so the existence
    // of the readonly property 'x' on the prototype should not cause exceptions.
    check_interceptor_ic(Some(interceptor_load_xic_getter_plain), /* query callback */ None, c"'use strict';let p = {};Object.defineProperty(p, 'x',                       {value: 153, writable: false});o.__proto__ = p;let result = 0;let r;for (var i = 0; i < 20; i++) {  r = { __proto__: o };  try {    r.x = i;    result++;  } catch (e) {}}result".as_ptr(), optional::<i32>::from_v(20));
}

pub static REGISTER_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_shadows_read_only_property() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY.p(),
        Some(test_interceptor_shadows_read_only_property),
        c"InterceptorShadowsReadOnlyProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_shadows_read_only_property() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_SHADOWS_READ_ONLY_PROPERTY.p(),
        Some(test_interceptor_shadows_read_only_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorShadowsReadOnlyProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_accessor(
        isolate,
        parent,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        Some(simple_getter_callback),
        Some(simple_setter_callback),
    );
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var child = new Child;child.age = 10;".as_ptr());
    expect_boolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    expect_int32(c"child.age".as_ptr(), 10);
    expect_int32(c"child.accessor_age".as_ptr(), 10);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_accessors() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_accessors),
        c"EmptyInterceptorDoesNotShadowAccessors".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_accessors() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_accessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_ACCESSORS.p());
}

pub unsafe fn test_empty_interceptor_vs_store_global_ics() {
    // In sloppy mode storing to global must succeed.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;    result++;  } catch (e) {}}result + x".as_ptr(), optional::<i32>::from_v(20 + 19));
    // In strict mode storing to global must throw.
    check_interceptor_ic(Some(empty_interceptor_getter_plain), Some(has_ic_query_plain_name_absent), c"'use strict';globalThis.__proto__ = o;let result = 0;for (var i = 0; i < 20; i++) {  try {    x = i;  } catch (e) {    result++;  }}result + (typeof(x) === 'undefined' ? 100 : 0)".as_ptr(), optional::<i32>::from_v(120));
}

pub static REGISTER_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_vs_store_global_ics() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS.p(),
        Some(test_empty_interceptor_vs_store_global_ics),
        c"EmptyInterceptorVsStoreGlobalICs".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_vs_store_global_ics() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS.p(),
        Some(test_empty_interceptor_vs_store_global_ics),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorVsStoreGlobalICs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EMPTY_INTERCEPTOR_VS_STORE_GLOBAL_ICS.p());
}

pub unsafe fn check_global_interceptor_ic(
    getter: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32>,
    setter: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32>,
    query: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> u32>,
    flags: PropertyHandlerFlags,
    source: *const i8,
    mut expected: optional<i32>,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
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
        Local::<Data>::new(),
        flags,
    );
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const templ_global), &raw const config);
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            templ_global,
            Local::<Value>::new()
        )
    );
    let global_proxy = Utils::open_direct_handle::<Object, JSReceiver>(Context::global(LocalContext::arrow(context)));
    check!(is_js_global_proxy_heap_object(global_proxy.deref().base), c"IsJSGlobalProxy(*global_proxy)");
    let global = DirectHandle::<JSGlobalObject>::with_object(
        cast::<TaggedJSPrototype, Tagged<JSGlobalObject>, JSGlobalObject, Union<JSReceiver, Null>>(Map::prototype(
            HeapObject::map(global_proxy.arrow().arrow().arrow() as *const HeapObject).arrow(),
        )),
        CcTest::i_isolate(),
    );
    check!(
        Map::has_named_interceptor(HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject).arrow()),
        c"global->map()->has_named_interceptor()"
    );
    let value = compile_run_str(source);
    if expected.to_bool() {
        check_eq!(
            *optional::<i32>::deref_mut(&raw mut expected),
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&raw const value),
                LocalContext::local(context)
            )),
            c"*expected == value->Int32Value(context.local()).FromJust()"
        );
    } else {
        check!(value.base.base.is_empty(), c"value.IsEmpty()");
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
    check_global_interceptor_ic(Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain), Some(generic_interceptor_query_plain), flags, c"\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n            result++;\n          } catch (e) {\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n            result++;\n          } catch (e) {\n          }\n        }\n\n        // Check contextual stores succeeded.\n        result += ($x === 19  ? 0 : 100);\n        result += ($y === 153 ? 0 : 1000);\n\n        result\n      ".as_ptr(), optional::<i32>::from_v(40));
    // In strict mode storing to global must throw.
    //
    //
    //
    //
    check_global_interceptor_ic(Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain), Some(generic_interceptor_query_plain), flags, c"\n        'use strict';\n\n        // Make interceptor behave like it has a read-only property \"$y\".\n        Object.defineProperty(globalThis, '_str_$y',\n                              {value: 153, writable: false});\n\n        let result = 0;\n\n        result += (typeof($x) === 'undefined' ? 0 : 10000);\n        result += ($y === 153                 ? 0 : 10000);\n\n        for (var i = 0; i < 20; i++) {\n          try {\n            $x = i;  // not intercepted, absent variable\n          } catch (e) {\n            result++;\n          }\n        }\n        for (var i = 0; i < 20; i++) {\n          try {\n            $y = i;  // intercepted, read only property\n          } catch (e) {\n            result++;\n          }\n        }\n\n        // Check contextual stores did not happen.\n        result += (typeof($x) === 'undefined' ? 0 : 100);\n        result += ($y === 153                 ? 0 : 1000);\n\n        result\n      ".as_ptr(), optional::<i32>::from_v(40));
}

/// Checks correctness of global objects with interceptor vs contextual stores.
pub unsafe fn test_store_global_ic_with_global_non_masking_interceptor() {
    let masking = false;
    store_global_ic_with_global_interceptor(masking);
}

pub static REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_store_global_ic_with_global_non_masking_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR.p(),
        Some(test_store_global_ic_with_global_non_masking_interceptor),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_store_global_ic_with_global_non_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_NON_MASKING_INTERCEPTOR.p(),
        Some(test_store_global_ic_with_global_non_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"StoreGlobalICWithGlobalNonMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p(),
        Some(test_store_global_ic_with_global_masking_interceptor),
        c"StoreGlobalICWithGlobalMaskingInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_store_global_ic_with_global_masking_interceptor() {
    CcTest::construct(
        REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p(),
        Some(test_store_global_ic_with_global_masking_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"StoreGlobalICWithGlobalMaskingInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_STORE_GLOBAL_IC_WITH_GLOBAL_MASKING_INTERCEPTOR.p());
}

pub unsafe fn test_legacy_interceptor_does_not_see_symbols() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    let age = Symbol::make(isolate, v8_str(c"age".as_ptr()));
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_accessor(
        isolate,
        parent,
        Local::<Name>::from_local_symbol(age),
        Some(symbol_getter_callback),
        Some(symbol_setter_callback),
    );
    add_string_only_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"age".as_ptr())),
        Local::<Value>::from_local_symbol(age),
    ));
    compile_run_str(c"var child = new Child;child[age] = 10;".as_ptr());
    expect_int32(c"child[age]".as_ptr(), 10);
    expect_boolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    expect_boolean(c"child.hasOwnProperty('accessor_age')".as_ptr(), true);
}

pub static REGISTER_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_legacy_interceptor_does_not_see_symbols() {
    RegisterThreadedTest::construct(
        REGISTER_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS.p(),
        Some(test_legacy_interceptor_does_not_see_symbols),
        c"LegacyInterceptorDoesNotSeeSymbols".as_ptr(),
    );
}

pub static REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_legacy_interceptor_does_not_see_symbols() {
    CcTest::construct(
        REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS.p(),
        Some(test_legacy_interceptor_does_not_see_symbols),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"LegacyInterceptorDoesNotSeeSymbols".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LEGACY_INTERCEPTOR_DOES_NOT_SEE_SYMBOLS.p());
}

pub unsafe fn test_generic_interceptor_does_see_symbols() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let parent = FunctionTemplate::make(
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
    let child = FunctionTemplate::make(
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
    let age = Symbol::make(isolate, v8_str(c"age".as_ptr()));
    let anon = Symbol::make(isolate, Local::<String>::new());
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_accessor(
        isolate,
        parent,
        Local::<Name>::from_local_symbol(age),
        Some(symbol_getter_callback),
        Some(symbol_setter_callback),
    );
    add_interceptor(child, Some(generic_interceptor_getter_plain), Some(generic_interceptor_setter_plain));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"age".as_ptr())),
        Local::<Value>::from_local_symbol(age),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"anon".as_ptr())),
        Local::<Value>::from_local_symbol(anon),
    ));
    compile_run_str(c"var child = new Child;child[age] = 10;".as_ptr());
    expect_int32(c"child[age]".as_ptr(), 10);
    expect_int32(c"child._sym_age".as_ptr(), 10);
    // Check that it also sees strings.
    compile_run_str(c"child.$foo = 47".as_ptr());
    expect_int32(c"child.$foo".as_ptr(), 47);
    expect_int32(c"child._str_$foo".as_ptr(), 47);
    // Check that the interceptor can punt (in this case, on anonymous symbols).
    compile_run_str(c"child[anon] = 31337".as_ptr());
    expect_int32(c"child[anon]".as_ptr(), 31337);
}

pub static REGISTER_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_generic_interceptor_does_see_symbols() {
    RegisterThreadedTest::construct(
        REGISTER_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS.p(),
        Some(test_generic_interceptor_does_see_symbols),
        c"GenericInterceptorDoesSeeSymbols".as_ptr(),
    );
}

pub static REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_generic_interceptor_does_see_symbols() {
    CcTest::construct(
        REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS.p(),
        Some(test_generic_interceptor_does_see_symbols),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GenericInterceptorDoesSeeSymbols".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GENERIC_INTERCEPTOR_DOES_SEE_SYMBOLS.p());
}

pub unsafe fn test_named_property_handler_getter() {
    *ECHO_NAMED_CALL_COUNT.p() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(echo_named_property_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    check_eq!(0, *ECHO_NAMED_CALL_COUNT.p(), c"0 == echo_named_call_count");
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"obj.x".as_ptr())),
        LocalContext::local(env),
    ));
    check_eq!(1, *ECHO_NAMED_CALL_COUNT.p(), c"1 == echo_named_call_count");
    let code: *const i8 = c"var str = 'oddle'; obj[str] + obj.poddle;".as_ptr();
    let str_ = compile_run_str(code);
    rt::object!(value = Utf8Value::construct(isolate, str_));
    check_eq!(0, strcmp(Utf8Value::deref(value), c"oddlepoddle".as_ptr()), c"0 == strcmp(*value, \"oddlepoddle\")");
    // Check default behavior
    check_eq!(10, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&v8_compile_str(c"obj.flob = 10;".as_ptr())), LocalContext::local(env)))), LocalContext::local(env))), c"10 == v8_compile(\"obj.flob = 10;\") ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()");
    check!(
        Value::boolean_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(c"'myProperty' in obj".as_ptr())),
                LocalContext::local(env)
            ))),
            isolate
        ),
        c"v8_compile(\"'myProperty' in obj\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
    check!(
        Value::boolean_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(c"delete obj.myProperty".as_ptr())),
                LocalContext::local(env)
            ))),
            isolate
        ),
        c"v8_compile(\"delete obj.myProperty\") ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static REGISTER_NAMED_PROPERTY_HANDLER_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_property_handler_getter() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_PROPERTY_HANDLER_GETTER.p(),
        Some(test_named_property_handler_getter),
        c"NamedPropertyHandlerGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_property_handler_getter() {
    CcTest::construct(
        REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER.p(),
        Some(test_named_property_handler_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedPropertyHandlerGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER.p());
}

pub unsafe fn not_intercepting_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn not_intercepting_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    not_intercepting_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn intercepting_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::Yes
}

pub unsafe fn intercepting_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn check_descriptor_in_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(!PropertyDescriptor::has_writable(desc), c"!desc.has_writable()");
    check!(!PropertyDescriptor::has_value(desc), c"!desc.has_value()");
    check!(!PropertyDescriptor::has_enumerable(desc), c"!desc.has_enumerable()");
    check!(PropertyDescriptor::has_configurable(desc), c"desc.has_configurable()");
    check!(!PropertyDescriptor::configurable(desc), c"!desc.configurable()");
    check!(PropertyDescriptor::has_get(desc), c"desc.has_get()");
    check!(Value::is_function(Local::<Value>::arrow(&PropertyDescriptor::get(desc))), c"desc.get()->IsFunction()");
    check!(PropertyDescriptor::has_set(desc), c"desc.has_set()");
    check!(Value::is_undefined(Local::<Value>::arrow(&PropertyDescriptor::set(desc))), c"desc.set()->IsUndefined()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Intercept defineProperty()
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(not_intercepting_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".as_ptr();
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_descriptor_in_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {get: function(){ return 42; }, set: undefined,configurable: 0});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ2,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(intercepting_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ2),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK.p(),
        Some(test_property_definer_callback),
        c"PropertyDefinerCallback".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK.p(),
        Some(test_property_definer_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK.p());
}

pub unsafe fn not_intercepting_property_define_callback_indexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn not_intercepting_property_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    not_intercepting_property_define_callback_indexed(p0, p1, p2) as u32
}

pub unsafe fn intercepting_property_define_callback_indexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Intercepted::Yes
}

pub unsafe fn intercepting_property_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    intercepting_property_define_callback_indexed(p0, p1, p2) as u32
}

pub unsafe fn check_descriptor_in_define_callback_indexed(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(!PropertyDescriptor::has_writable(desc), c"!desc.has_writable()");
    check!(!PropertyDescriptor::has_value(desc), c"!desc.has_value()");
    check!(PropertyDescriptor::has_enumerable(desc), c"desc.has_enumerable()");
    check!(PropertyDescriptor::enumerable(desc), c"desc.enumerable()");
    check!(!PropertyDescriptor::has_configurable(desc), c"!desc.has_configurable()");
    check!(PropertyDescriptor::has_get(desc), c"desc.has_get()");
    check!(Value::is_function(Local::<Value>::arrow(&PropertyDescriptor::get(desc))), c"desc.get()->IsFunction()");
    check!(PropertyDescriptor::has_set(desc), c"desc.has_set()");
    check!(Value::is_undefined(Local::<Value>::arrow(&PropertyDescriptor::set(desc))), c"desc.set()->IsUndefined()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_callback_indexed_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_callback_indexed(p0, p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_indexed() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Intercept defineProperty()
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(not_intercepting_property_define_callback_indexed_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".as_ptr();
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept defineProperty() for correct accessor descriptor
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_descriptor_in_define_callback_indexed_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {get: function(){ return 42; }, set: undefined,enumerable: true});obj[2];".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Do not intercept defineProperty()
    let templ2 = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ2,
        ))),
        &IndexedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(intercepting_property_define_callback_indexed_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ2),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj[2] = 17; Object.defineProperty(obj, 2, {value: 42});obj[2];".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_INDEXED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_indexed() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_INDEXED.p(),
        Some(test_property_definer_callback_indexed),
        c"PropertyDefinerCallbackIndexed".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_indexed() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED.p(),
        Some(test_property_definer_callback_indexed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackIndexed".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_INDEXED.p());
}

/// Test that freeze() is intercepted.
pub unsafe fn test_property_definer_callback_for_freeze() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(intercepting_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.freeze(obj.x); Object.isFrozen(obj.x);".as_ptr();
    check!(
        Value::boolean_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            isolate
        ),
        c"v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->BooleanValue(isolate)"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_for_freeze() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE.p(),
        Some(test_property_definer_callback_for_freeze),
        c"PropertyDefinerCallbackForFreeze".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_for_freeze() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE.p(),
        Some(test_property_definer_callback_for_freeze),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackForFreeze".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_FOR_FREEZE.p());
}

// Check that the descriptor passed to the callback is enumerable.

pub unsafe fn check_enumerable_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(PropertyDescriptor::has_value(desc), c"desc.has_value()");
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&PropertyDescriptor::value(desc)),
            Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info))
        )),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(PropertyDescriptor::has_enumerable(desc), c"desc.has_enumerable()");
    check!(PropertyDescriptor::enumerable(desc), c"desc.enumerable()");
    check!(!PropertyDescriptor::has_writable(desc), c"!desc.has_writable()");
    Intercepted::Yes
}

pub unsafe fn check_enumerable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_enumerable_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_enumerable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_enumerable_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, enumerable: true});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_ENUMERABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_enumerable() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_ENUMERABLE.p(),
        Some(test_property_definer_callback_enumerable),
        c"PropertyDefinerCallbackEnumerable".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_enumerable() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE.p(),
        Some(test_property_definer_callback_enumerable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackEnumerable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_ENUMERABLE.p());
}

// Check that the descriptor passed to the callback is configurable.

pub unsafe fn check_configurable_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(PropertyDescriptor::has_value(desc), c"desc.has_value()");
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&PropertyDescriptor::value(desc)),
            Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info))
        )),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(PropertyDescriptor::has_configurable(desc), c"desc.has_configurable()");
    check!(PropertyDescriptor::configurable(desc), c"desc.configurable()");
    Intercepted::Yes
}

pub unsafe fn check_configurable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_configurable_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_configurable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_configurable_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 =
        c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, configurable: true});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_configurable() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE.p(),
        Some(test_property_definer_callback_configurable),
        c"PropertyDefinerCallbackConfigurable".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_configurable() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE.p(),
        Some(test_property_definer_callback_configurable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackConfigurable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_CONFIGURABLE.p());
}

// Check that the descriptor passed to the callback is writable.

pub unsafe fn check_writable_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(PropertyDescriptor::has_writable(desc), c"desc.has_writable()");
    check!(PropertyDescriptor::writable(desc), c"desc.writable()");
    Intercepted::Yes
}

pub unsafe fn check_writable_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_writable_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_writable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_writable_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; Object.defineProperty(obj, 'x', {value: 42, writable: true});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WRITABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_writable() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_WRITABLE.p(),
        Some(test_property_definer_callback_writable),
        c"PropertyDefinerCallbackWritable".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_writable() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE.p(),
        Some(test_property_definer_callback_writable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWritable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WRITABLE.p());
}

// Check that the descriptor passed to the callback has a getter.

pub unsafe fn check_getter_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(PropertyDescriptor::has_get(desc), c"desc.has_get()");
    check!(!PropertyDescriptor::has_set(desc), c"!desc.has_set()");
    Intercepted::Yes
}

pub unsafe fn check_getter_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_getter_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_with_getter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_getter_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17;Object.defineProperty(obj, 'x', {get: function() {return 42;}});obj.x;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_with_getter() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_GETTER.p(),
        Some(test_property_definer_callback_with_getter),
        c"PropertyDefinerCallbackWithGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_with_getter() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER.p(),
        Some(test_property_definer_callback_with_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWithGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_GETTER.p());
}

// Check that the descriptor passed to the callback has a setter.

pub unsafe fn check_setter_property_define_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check!(PropertyDescriptor::has_set(desc), c"desc.has_set()");
    check!(!PropertyDescriptor::has_get(desc), c"!desc.has_get()");
    Intercepted::Yes
}

pub unsafe fn check_setter_property_define_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_setter_property_define_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_with_setter() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_setter_property_define_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"Object.defineProperty(obj, 'x', {set: function() {return 42;}});obj.x = 17;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_with_setter() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_WITH_SETTER.p(),
        Some(test_property_definer_callback_with_setter),
        c"PropertyDefinerCallbackWithSetter".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_with_setter() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER.p(),
        Some(test_property_definer_callback_with_setter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackWithSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_WITH_SETTER.p());
}

pub static DEFINER_CALLS: rt::Global<VectorStringAllocator> = rt::Global::zeroed();

pub unsafe fn start_definer_calls() {
    rt::at_exit!(DEFINER_CALLS.p());
}

pub unsafe fn log_definer_calls_and_continue_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::object!(
        utf8 = Utf8Value::construct(
            PropertyCallbackInfo::<Boolean>::get_isolate(info),
            Local::<Value>::from_local_name(name)
        )
    );
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::push_back_move_string_basic_string(DEFINER_CALLS.p(), t.live());
    }
    Intercepted::No
}

pub unsafe fn log_definer_calls_and_continue_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    log_definer_calls_and_continue_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn log_definer_calls_and_stop_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    rt::object!(
        utf8 = Utf8Value::construct(
            PropertyCallbackInfo::<Boolean>::get_isolate(info),
            Local::<Value>::from_local_name(name)
        )
    );
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::push_back_move_string_basic_string(DEFINER_CALLS.p(), t.live());
    }
    Intercepted::Yes
}

pub unsafe fn log_definer_calls_and_stop_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    log_definer_calls_and_stop_callback(rt::same_bytes(p0), p1, p2) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnICInterceptorConfig {
    pub code: basic_string<i8>,
    pub intercepted_defines: VectorStringAllocator,
}

impl DefineNamedOwnICInterceptorConfig {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).code, &raw const (*p1).code);
        VectorStringAllocator::construct_copy_string(
            &raw mut (*this).intercepted_defines,
            &raw const (*p1).intercepted_defines,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringAllocator::destroy_2(&raw mut (*this).intercepted_defines);
        <basic_string<i8>>::destroy(&raw mut (*this).code);
    }
}

impl ConstructCopy<*const DefineNamedOwnICInterceptorConfig, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for DefineNamedOwnICInterceptorConfig
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        DefineNamedOwnICInterceptorConfig::construct_copy(this, p1)
    }
}

impl Destroy<(), (), (), 0, 0, 0> for DefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DefineNamedOwnICInterceptorConfig::destroy(this) }
}

impl rt::Destroy for DefineNamedOwnICInterceptorConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut DefineNamedOwnICInterceptorConfig) { DefineNamedOwnICInterceptorConfig::destroy(this) }
}

pub static CONFIGS: rt::Global<VectorDefineNamedOwnICInterceptorConfig> = rt::Global::zeroed();

pub unsafe fn start_configs() {
    {
        rt::temp!(t, [basic_string<i8>; 3]);
        rt::temp!(t_2, [basic_string<i8>; 3]);
        rt::temp!(t_3, [basic_string<i8>; 3]);
        rt::temp!(t_4, [basic_string<i8>; 3]);
        rt::temp!(t_5, [DefineNamedOwnICInterceptorConfig; 4]);
        let a = t_5.p() as *mut DefineNamedOwnICInterceptorConfig;
        <basic_string<i8>>::construct_with_s(&raw mut (*a).code, c"\n          class ClassWithNormalField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'normalField',\n                { writable: true, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            normalField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithNormalField(obj);\n          stop ? (obj.field === undefined && obj.normalField === undefined)\n            : (obj.field === 1 && obj.normalField === 'written')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_2 = t.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_2, c"normalField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_2.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_2.add(2), c"normalField".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*a).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 },
        );
        let v = a.add(1);
        <basic_string<i8>>::construct_with_s(&raw mut (*v).code, c"\n            let setterCalled = false;\n            class ClassWithSetterField extends Base {\n              field = (() => {\n                Object.defineProperty(\n                  this,\n                  'setterField',\n                  { configurable: true, set(val) { setterCalled = true; } }\n                );\n                return 1;\n              })();\n              setterField = 'written';\n              constructor(arg) {\n                super(arg);\n              }\n            }\n            new ClassWithSetterField(obj);\n            !setterCalled &&\n              (stop ? (obj.field === undefined && obj.setterField === undefined)\n                : (obj.field === 1 && obj.setterField === 'written'))".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_3 = t_2.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_3, c"setterField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_3.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_3.add(2), c"setterField".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*v).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin: t_2.live() as *const basic_string<i8>, __size: 3 },
        );
        let v_2 = a.add(2);
        <basic_string<i8>>::construct_with_s(&raw mut (*v_2).code, c"\n          class ClassWithReadOnlyField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'readOnlyField',\n                { writable: false, configurable: true, value: 'initial'}\n              );\n              return 1;\n            })();\n            readOnlyField = 'written';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          new ClassWithReadOnlyField(obj);\n          stop ? (obj.field === undefined && obj.readOnlyField === undefined)\n            : (obj.field === 1 && obj.readOnlyField === 'written')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_4 = t_3.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_4, c"readOnlyField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_4.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_4.add(2), c"readOnlyField".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*v_2).intercepted_defines,
            /* intercepted defines */
            initializer_list::<basic_string<i8>> { __begin: t_3.live() as *const basic_string<i8>, __size: 3 },
        );
        let v_3 = a.add(3);
        <basic_string<i8>>::construct_with_s(&raw mut (*v_3).code, c"\n          class ClassWithNonConfigurableField extends Base {\n            field = (() => {\n              Object.defineProperty(\n                this,\n                'nonConfigurableField',\n                { writable: false, configurable: false, value: 'initial'}\n              );\n              return 1;\n            })();\n            nonConfigurableField = 'configured';\n            constructor(arg) {\n              super(arg);\n            }\n          }\n          let nonConfigurableThrown = false;\n          try { new ClassWithNonConfigurableField(obj); }\n          catch { nonConfigurableThrown = true; }\n          stop ? (!nonConfigurableThrown && obj.field === undefined\n                  && obj.nonConfigurableField === undefined)\n              : (nonConfigurableThrown && obj.field === 1\n                && obj.nonConfigurableField === 'initial')".as_ptr(), rt::zeroed!(allocator<i8>));
        let a_5 = t_4.p() as *mut basic_string<i8>;
        <basic_string<i8>>::construct_with_s(a_5, c"nonConfigurableField".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_5.add(1), c"field".as_ptr(), rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::construct_with_s(a_5.add(2), c"nonConfigurableField".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            &raw mut (*v_3).intercepted_defines,
            initializer_list::<basic_string<i8>> { __begin: t_4.live() as *const basic_string<i8>, __size: 3 },
        );
        VectorDefineNamedOwnICInterceptorConfig::construct_from_initializer_list_initializer_list(
            CONFIGS.p(),
            initializer_list::<DefineNamedOwnICInterceptorConfig> {
                __begin: t_5.live() as *const DefineNamedOwnICInterceptorConfig,
                __size: 4,
            },
        );
    }
    rt::at_exit!(CONFIGS.p());
}

pub unsafe fn check_property_definer_callback_in_define_named_own_ic(context: Local<Context>, stop: bool) {
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(
            c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }".as_ptr(),
        )),
        context,
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(if stop {
            c"var stop = true;".as_ptr()
        } else {
            c"var stop = false;".as_ptr()
        })),
        context,
    ));
    for config in rt::each(
        VectorDefineNamedOwnICInterceptorConfig::begin(CONFIGS.p()).__i,
        VectorDefineNamedOwnICInterceptorConfig::end(CONFIGS.p()).__i,
    ) {
        rt::printf(
            c"stop = %s, running...\n%s\n".as_ptr(),
            rt::va!(
                if stop { c"true".as_ptr() } else { c"false".as_ptr() },
                <basic_string<i8>>::c_str(&raw const (*config).code)
            ),
        );
        VectorStringAllocator::clear_2(DEFINER_CALLS.p());
        // Create the object with interceptors.
        let templ = FunctionTemplate::make(
            CcTest::isolate(),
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
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const templ,
            ))),
            &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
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
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
        );
        let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                context,
            ))),
            context,
        ));
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
            Local::<Value>::from_local_object(obj),
        ));
        check!(
            Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(<basic_string<i8>>::c_str(&raw const (*config).code))),
                context
            )))),
            c"v8_compile(config.code.c_str()) ->Run(context) .ToLocalChecked() ->IsTrue()"
        );
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(DEFINER_CALLS.p()) {
            rt::printf(
                c"define %s\n".as_ptr(),
                rt::va!(<basic_string<i8>>::c_str(VectorStringAllocator::index(DEFINER_CALLS.p(), i))),
            );
            i += 1;
        }
        check_eq_3!(
            VectorStringAllocator::size(&raw const (*config).intercepted_defines),
            VectorStringAllocator::size(DEFINER_CALLS.p()),
            c"config.intercepted_defines.size() == definer_calls.size()"
        );
        for i in 0..VectorStringAllocator::size(&raw const (*config).intercepted_defines) {
            let _cmp = cmp_eq_impl_string_2(
                VectorStringAllocator::index(&raw mut (*config).intercepted_defines, i),
                VectorStringAllocator::index(DEFINER_CALLS.p(), i),
            );
            rt::check!(_cmp, v8_fatal, c"config.intercepted_defines[i] == definer_calls[i]");
        }
    }
}

pub unsafe fn test_property_definer_callback_in_define_named_own_ic() {
    {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        check_property_definer_callback_in_define_named_own_ic(LocalContext::local(env), true);
    }
    {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        check_property_definer_callback_in_define_named_own_ic(LocalContext::local(env), false);
    }
    {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        FlagList::enforce_flag_implications();
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        check_property_definer_callback_in_define_named_own_ic(LocalContext::local(env), true);
    }
    {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).lazy_feedback_allocation, false);
        FlagList::enforce_flag_implications();
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(env)));
        check_property_definer_callback_in_define_named_own_ic(LocalContext::local(env), false);
    }
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_in_define_named_own_ic() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p(),
        Some(test_property_definer_callback_in_define_named_own_ic),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_in_define_named_own_ic() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p(),
        Some(test_property_definer_callback_in_define_named_own_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackInDefineNamedOwnIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_IN_DEFINE_NAMED_OWN_IC.p());
}

pub static DESCRIPTOR_CALLBACK_COUNT: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn check_descriptor_in_define_named_own_ic_callback(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *DESCRIPTOR_CALLBACK_COUNT.p() = (*DESCRIPTOR_CALLBACK_COUNT.p()).wrapping_add(1);
    check!(PropertyDescriptor::has_value(desc), c"desc.has_value()");
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&PropertyDescriptor::value(desc)),
            Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info))
        )),
        c"42 == desc.value() ->Int32Value(info.GetIsolate()->GetCurrentContext()) .FromJust()"
    );
    check!(PropertyDescriptor::has_writable(desc), c"desc.has_writable()");
    check!(PropertyDescriptor::writable(desc), c"desc.writable()");
    check!(PropertyDescriptor::has_enumerable(desc), c"desc.has_enumerable()");
    check!(PropertyDescriptor::enumerable(desc), c"desc.enumerable()");
    check!(PropertyDescriptor::has_configurable(desc), c"desc.has_configurable()");
    check!(PropertyDescriptor::configurable(desc), c"desc.configurable()");
    Intercepted::Yes
}

pub unsafe fn check_descriptor_in_define_named_own_ic_callback_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    check_descriptor_in_define_named_own_ic_callback(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn test_property_definer_callback_descriptor_in_define_named_own_ic() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            None,
            None,
            None,
            Some(check_descriptor_in_define_named_own_ic_callback_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    *DESCRIPTOR_CALLBACK_COUNT.p() = 0;
    compile_run_str(c"\n    class Base {\n      constructor(arg) {\n        return arg;\n      }\n    }\n    class Derived extends Base {\n      field = 42;\n    }\n    new Derived(obj);\n  ".as_ptr());
    check_eq!(1, *DESCRIPTOR_CALLBACK_COUNT.p(), c"1 == descriptor_callback_count");
}

pub static REGISTER_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_property_definer_callback_descriptor_in_define_named_own_ic() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p(),
        Some(test_property_definer_callback_descriptor_in_define_named_own_ic),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_property_definer_callback_descriptor_in_define_named_own_ic() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p(),
        Some(test_property_definer_callback_descriptor_in_define_named_own_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDefinerCallbackDescriptorInDefineNamedOwnIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DEFINER_CALLBACK_DESCRIPTOR_IN_DEFINE_NAMED_OWN_IC.p());
}

pub unsafe fn empty_property_descriptor_callback(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    Intercepted::No
}

pub unsafe fn empty_property_descriptor_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    empty_property_descriptor_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn intercepting_property_descriptor_callback(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // Intercept the operation and return some descriptor.
    let code: *const i8 = c"var desc = {value: 42};desc;".as_ptr();
    let descriptor = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(code)),
        Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
    ));
    ReturnValue::<Value>::set_local::<Value>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), descriptor);
    Intercepted::Yes
}

pub unsafe fn intercepting_property_descriptor_callback_plain(
    p0: usize,
    p1: *const PropertyCallbackInfo<Value>,
) -> u32 {
    intercepting_property_descriptor_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_property_descriptor_callback() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Normal behavior of getOwnPropertyDescriptor() with empty callback.
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            Some(empty_property_descriptor_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".as_ptr();
    check_eq!(
        17,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"17 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
    // Intercept getOwnPropertyDescriptor().
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            None,
            None,
            Some(intercepting_property_descriptor_callback_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let code: *const i8 = c"obj.x = 17; var desc = Object.getOwnPropertyDescriptor(obj, 'x');desc.value;".as_ptr();
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&v8_compile_str(code)),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"42 == v8_compile(code) ->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_PROPERTY_DESCRIPTOR_CALLBACK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_descriptor_callback() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_DESCRIPTOR_CALLBACK.p(),
        Some(test_property_descriptor_callback),
        c"PropertyDescriptorCallback".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_descriptor_callback() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK.p(),
        Some(test_property_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_DESCRIPTOR_CALLBACK.p());
}

pub static ECHO_INDEXED_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn echo_indexed_property(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(637.0)) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_value()
        )),
        c"v8_num(637) ->Equals(info.GetIsolate()->GetCurrentContext(), info.DataV2().As<v8::Value>()) .FromJust()"
    );
    *ECHO_INDEXED_CALL_COUNT.p() = (*ECHO_INDEXED_CALL_COUNT.p()).wrapping_add(1);
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num(index as f64),
    );
    Intercepted::Yes
}

pub unsafe fn echo_indexed_property_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    echo_indexed_property(p0, p1) as u32
}

pub unsafe fn test_indexed_property_handler_getter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            Some(echo_indexed_property_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::from_local_number(v8_num(637.0)),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    let script = v8_compile_str(c"obj[900]".as_ptr());
    check_eq!(
        900,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                LocalContext::local(env)
            ))),
            LocalContext::local(env)
        )),
        c"900 == script->Run(env.local()) .ToLocalChecked() ->Int32Value(env.local()) .FromJust()"
    );
}

pub static REGISTER_INDEXED_PROPERTY_HANDLER_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_property_handler_getter() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_PROPERTY_HANDLER_GETTER.p(),
        Some(test_indexed_property_handler_getter),
        c"IndexedPropertyHandlerGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_property_handler_getter() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER.p(),
        Some(test_indexed_property_handler_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedPropertyHandlerGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_PROPERTY_HANDLER_GETTER.p());
}

pub unsafe fn test_property_handler_in_prototype() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            Some(dummy_indexed_property_getter_plain),
            Some(dummy_indexed_property_setter_plain),
            Some(dummy_indexed_property_query_plain),
            Some(dummy_indexed_property_deleter_plain),
            Some(dummy_indexed_property_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(dummy_named_property_getter_plain),
            Some(dummy_named_property_setter_plain),
            Some(dummy_named_property_query_plain),
            Some(dummy_named_property_deleter_plain),
            Some(dummy_named_property_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let bottom = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let top = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let middle = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
        Local::<Object>::arrow(&raw const bottom),
        LocalContext::local(env),
        Local::<Value>::from_local_object(middle),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
        Local::<Object>::arrow(&raw const middle),
        LocalContext::local(env),
        Local::<Value>::from_local_object(top),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(bottom),
    ));
    // Indexed and named get.
    compile_run_str(c"obj[0]".as_ptr());
    compile_run_str(c"obj.x".as_ptr());
    // Indexed and named set.
    compile_run_str(c"obj[1] = 42".as_ptr());
    compile_run_str(c"obj.y = 42".as_ptr());
    // Indexed and named query.
    compile_run_str(c"0 in obj".as_ptr());
    compile_run_str(c"'x' in obj".as_ptr());
    // Indexed and named deleter.
    compile_run_str(c"delete obj[0]".as_ptr());
    compile_run_str(c"delete obj.x".as_ptr());
    // Enumerators.
    compile_run_str(c"for (var p in obj) ;".as_ptr());
}

pub static REGISTER_PROPERTY_HANDLER_IN_PROTOTYPE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_property_handler_in_prototype() {
    RegisterThreadedTest::construct(
        REGISTER_PROPERTY_HANDLER_IN_PROTOTYPE.p(),
        Some(test_property_handler_in_prototype),
        c"PropertyHandlerInPrototype".as_ptr(),
    );
}

pub static REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler_in_prototype() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE.p(),
        Some(test_property_handler_in_prototype),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyHandlerInPrototype".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE.p());
}

pub unsafe fn test_property_handler_in_prototype_with_define() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = FunctionTemplate::make(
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
    // Originally, the interceptor callbacks used to check receiver value passed
    // to the callbacks, but this functionality was removed, so now the test just
    // triggers interceptor callbacks which don't handle the requests.
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::with_definer(
            Some(dummy_indexed_property_getter_plain),
            Some(dummy_indexed_property_setter_plain),
            Some(dummy_indexed_property_descriptor_plain),
            Some(dummy_indexed_property_deleter_plain),
            Some(dummy_indexed_property_enumerator),
            Some(dummy_indexed_property_definer_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::with_definer(
            Some(dummy_named_property_getter_plain),
            Some(dummy_named_property_setter_plain),
            Some(dummy_named_property_descriptor_plain),
            Some(dummy_named_property_deleter_plain),
            Some(dummy_named_property_enumerator),
            Some(dummy_named_property_definer_plain),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let bottom = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let top = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    let middle = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
        Local::<Object>::arrow(&raw const bottom),
        LocalContext::local(env),
        Local::<Value>::from_local_object(middle),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
        Local::<Object>::arrow(&raw const middle),
        LocalContext::local(env),
        Local::<Value>::from_local_object(top),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(bottom),
    ));
    // Indexed and named get.
    compile_run_str(c"obj[0]".as_ptr());
    compile_run_str(c"obj.x".as_ptr());
    // Indexed and named set.
    compile_run_str(c"obj[1] = 42".as_ptr());
    compile_run_str(c"obj.y = 42".as_ptr());
    // Indexed and named deleter.
    compile_run_str(c"delete obj[0]".as_ptr());
    compile_run_str(c"delete obj.x".as_ptr());
    // Enumerators.
    compile_run_str(c"for (var p in obj) ;".as_ptr());
    // Indexed and named definer.
    compile_run_str(c"Object.defineProperty(obj, 2, {});".as_ptr());
    compile_run_str(c"Object.defineProperty(obj, 'z', {});".as_ptr());
    // Indexed and named propertyDescriptor.
    compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 2);".as_ptr());
    compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 'z');".as_ptr());
}

pub static REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_property_handler_in_prototype_with_define() {
    CcTest::construct(
        REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE.p(),
        Some(test_property_handler_in_prototype_with_define),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PropertyHandlerInPrototypeWithDefine".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PROPERTY_HANDLER_IN_PROTOTYPE_WITH_DEFINE.p());
}

pub static IS_BOOTSTRAPPING: rt::Global<bool> = rt::Global::new(false);

pub unsafe fn pre_property_handler_get(key: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"pre".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local_name(key),
        ))
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_local::<String>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            v8_str(c"PrePropertyHandler: pre".as_ptr()),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn pre_property_handler_get_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pre_property_handler_get(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn pre_property_handler_query(key: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"pre".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Integer>::get_isolate(info)),
            Local::<Value>::from_local_name(key),
        ))
    {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn pre_property_handler_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pre_property_handler_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_pre_property_handler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let desc = FunctionTemplate::make(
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const desc,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(pre_property_handler_get_plain),
            None,
            Some(pre_property_handler_query_plain),
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    *IS_BOOTSTRAPPING.p() = true;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const desc)),
            Local::<Value>::new()
        )
    );
    *IS_BOOTSTRAPPING.p() = false;
    compile_run_str(c"var pre = 'Object: pre'; var on = 'Object: on';".as_ptr());
    let result_pre = compile_run_str(c"pre".as_ptr());
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"PrePropertyHandler: pre".as_ptr())) as *const Value,
            LocalContext::local(env),
            result_pre
        )),
        c"v8_str(\"PrePropertyHandler: pre\") ->Equals(env.local(), result_pre) .FromJust()"
    );
    let result_on = compile_run_str(c"on".as_ptr());
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"Object: on".as_ptr())) as *const Value,
            LocalContext::local(env),
            result_on
        )),
        c"v8_str(\"Object: on\")->Equals(env.local(), result_on).FromJust()"
    );
    let result_post = compile_run_str(c"post".as_ptr());
    check!(result_post.base.base.is_empty(), c"result_post.IsEmpty()");
}

pub static REGISTER_PRE_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_pre_property_handler() {
    RegisterThreadedTest::construct(
        REGISTER_PRE_PROPERTY_HANDLER.p(),
        Some(test_pre_property_handler),
        c"PrePropertyHandler".as_ptr(),
    );
}

pub static REGISTER_TEST_PRE_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_pre_property_handler() {
    CcTest::construct(
        REGISTER_TEST_PRE_PROPERTY_HANDLER.p(),
        Some(test_pre_property_handler),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PrePropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PRE_PROPERTY_HANDLER.p());
}

pub unsafe fn test_empty_interceptor_break_transitions() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Constructor".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Ensure a and x share the descriptor array.
    compile_run_str(c"var o1 = new Constructor;o1.a = 1;Object.defineProperty(o1, 'x', {value: 10});".as_ptr());
    compile_run_str(c"var o2 = new Constructor;o2.a = 1;Object.defineProperty(o2, 'x', {value: 10});".as_ptr());
}

pub static REGISTER_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_break_transitions() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS.p(),
        Some(test_empty_interceptor_break_transitions),
        c"EmptyInterceptorBreakTransitions".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_break_transitions() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_BREAK_TRANSITIONS.p(),
        Some(test_empty_interceptor_break_transitions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorBreakTransitions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var child = new Child;var parent = child.__proto__;Object.defineProperty(parent, 'age',   {get: function(){ return this.accessor_age; },    set: function(v){ this.accessor_age = v; },    enumerable: true, configurable: true});child.age = 10;".as_ptr());
    expect_boolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    expect_int32(c"child.age".as_ptr(), 10);
    expect_int32(c"child.accessor_age".as_ptr(), 10);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_js_accessors() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_js_accessors),
        c"EmptyInterceptorDoesNotShadowJSAccessors".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_js_accessors() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_JS_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_js_accessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowJSAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let returns_42 = FunctionTemplate::make(
        isolate,
        Some(returns42),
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
    Template::set_accessor_property(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
            &raw const parent,
        ))) as *mut Template,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        returns_42,
        Local::<FunctionTemplate>::new(),
        NONE,
    );
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var child = new Child;var parent = child.__proto__;".as_ptr());
    expect_boolean(c"child.hasOwnProperty('age')".as_ptr(), false);
    expect_int32(c"child.age".as_ptr(), 42);
    // Check interceptor followup.
    expect_int32(c"var result;for (var i = 0; i < 4; ++i) {  result = child.age;}result".as_ptr(), 42);
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_shadow_api_accessors() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_api_accessors),
        c"EmptyInterceptorDoesNotShadowApiAccessors".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_shadow_api_accessors() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_SHADOW_API_ACCESSORS.p(),
        Some(test_empty_interceptor_does_not_shadow_api_accessors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotShadowApiAccessors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_interceptor(child, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var child = new Child;var parent = child.__proto__;parent.name = 'Alice';".as_ptr());
    expect_boolean(c"child.hasOwnProperty('name')".as_ptr(), false);
    expect_string(c"child.name".as_ptr(), c"Alice".as_ptr());
    compile_run_str(c"child.name = 'Bob';".as_ptr());
    expect_string(c"child.name".as_ptr(), c"Bob".as_ptr());
    expect_boolean(c"child.hasOwnProperty('name')".as_ptr(), true);
    expect_string(c"parent.name".as_ptr(), c"Alice".as_ptr());
}

pub static REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_empty_interceptor_does_not_affect_js_properties() {
    RegisterThreadedTest::construct(
        REGISTER_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES.p(),
        Some(test_empty_interceptor_does_not_affect_js_properties),
        c"EmptyInterceptorDoesNotAffectJSProperties".as_ptr(),
    );
}

pub static REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_empty_interceptor_does_not_affect_js_properties() {
    CcTest::construct(
        REGISTER_TEST_EMPTY_INTERCEPTOR_DOES_NOT_AFFECT_JS_PROPERTIES.p(),
        Some(test_empty_interceptor_does_not_affect_js_properties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EmptyInterceptorDoesNotAffectJSProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    add_accessor(
        isolate,
        templ,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        Some(simple_getter_callback),
        Some(simple_setter_callback),
    );
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);".as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"obj.interceptor_age".as_ptr(), 9999);
    // The last i goes to the accessor.
    expect_int32(c"obj.accessor_age".as_ptr(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_accessor() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR.p(),
        Some(test_switch_from_interceptor_to_accessor),
        c"SwitchFromInterceptorToAccessor".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_accessor() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR.p(),
        Some(test_switch_from_interceptor_to_accessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    add_accessor(
        isolate,
        templ,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        Some(simple_getter_callback),
        Some(simple_setter_callback),
    );
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var obj = new Obj;function setAge(i){ obj.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);".as_ptr(),
    );
    // All i >= 10000 go to the accessor.
    expect_int32(c"obj.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"obj.interceptor_age".as_ptr(), 9999);
}

pub static REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_accessor_to_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR.p(),
        Some(test_switch_from_accessor_to_interceptor),
        c"SwitchFromAccessorToInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_accessor_to_interceptor() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR.p(),
        Some(test_switch_from_accessor_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromAccessorToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_accessor(
        isolate,
        parent,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        Some(simple_getter_callback),
        Some(simple_setter_callback),
    );
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);"
            .as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"child.interceptor_age".as_ptr(), 9999);
    // The last i goes to the accessor.
    expect_int32(c"child.accessor_age".as_ptr(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_accessor_with_inheritance() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE.p(),
        Some(test_switch_from_interceptor_to_accessor_with_inheritance),
        c"SwitchFromInterceptorToAccessorWithInheritance".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_accessor_with_inheritance() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_ACCESSOR_WITH_INHERITANCE.p(),
        Some(test_switch_from_interceptor_to_accessor_with_inheritance),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToAccessorWithInheritance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let child = FunctionTemplate::make(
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_accessor(
        isolate,
        parent,
        Local::<Name>::from_local(v8_str(c"age".as_ptr())),
        Some(simple_getter_callback),
        Some(simple_setter_callback),
    );
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);"
            .as_ptr(),
    );
    // All i >= 10000 go to the accessor.
    expect_int32(c"child.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"child.interceptor_age".as_ptr(), 9999);
}

pub static REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_switch_from_accessor_to_interceptor_with_inheritance() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p(),
        Some(test_switch_from_accessor_to_interceptor_with_inheritance),
        c"SwitchFromAccessorToInterceptorWithInheritance".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_accessor_to_interceptor_with_inheritance() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p(),
        Some(test_switch_from_accessor_to_interceptor_with_inheritance),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromAccessorToInterceptorWithInheritance".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_ACCESSOR_TO_INTERCEPTOR_WITH_INHERITANCE.p());
}

pub unsafe fn test_switch_from_interceptor_to_js_accessor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 0; i <= 10000; i++) setAge(i);".as_ptr());
    // All i < 10000 go to the interceptor.
    expect_int32(c"obj.interceptor_age".as_ptr(), 9999);
    // The last i goes to the JavaScript accessor.
    expect_int32(c"obj.accessor_age".as_ptr(), 10000);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    expect_int32(c"obj.age".as_ptr(), 10000);
    expect_boolean(c"obj.hasOwnProperty('age')".as_ptr(), true);
    expect_undefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".as_ptr());
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_js_accessor() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR.p(),
        Some(test_switch_from_interceptor_to_js_accessor),
        c"SwitchFromInterceptorToJSAccessor".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_js_accessor() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR.p(),
        Some(test_switch_from_interceptor_to_js_accessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToJSAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_JS_ACCESSOR.p());
}

pub unsafe fn test_switch_from_js_accessor_to_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var obj = new Obj;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });for(var i = 20000; i >= 9999; i--) setAge(i);".as_ptr());
    // All i >= 10000 go to the accessor.
    expect_int32(c"obj.accessor_age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"obj.interceptor_age".as_ptr(), 9999);
    // The installed JavaScript getter is still intact.
    // This last part is a regression test for issue 1651 and relies on the fact
    // that both interceptor and accessor are being installed on the same object.
    expect_int32(c"obj.age".as_ptr(), 10000);
    expect_boolean(c"obj.hasOwnProperty('age')".as_ptr(), true);
    expect_undefined(c"Object.getOwnPropertyDescriptor(obj, 'age').value".as_ptr());
}

pub static REGISTER_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_js_accessor_to_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR.p(),
        Some(test_switch_from_js_accessor_to_interceptor),
        c"SwitchFromJSAccessorToInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_js_accessor_to_interceptor() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR.p(),
        Some(test_switch_from_js_accessor_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromJSAccessorToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_JS_ACCESSOR_TO_INTERCEPTOR.p());
}

pub unsafe fn test_switch_from_interceptor_to_property() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::make(
        CcTest::isolate(),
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
    let child = FunctionTemplate::make(
        CcTest::isolate(),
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 0; i <= 10000; i++) setAge(i);"
            .as_ptr(),
    );
    // All i < 10000 go to the interceptor.
    expect_int32(c"child.interceptor_age".as_ptr(), 9999);
    // The last i goes to child's own property.
    expect_int32(c"child.age".as_ptr(), 10000);
}

pub static REGISTER_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_interceptor_to_property() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY.p(),
        Some(test_switch_from_interceptor_to_property),
        c"SwitchFromInterceptorToProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_interceptor_to_property() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY.p(),
        Some(test_switch_from_interceptor_to_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromInterceptorToProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_INTERCEPTOR_TO_PROPERTY.p());
}

pub unsafe fn test_switch_from_property_to_interceptor() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let parent = FunctionTemplate::make(
        CcTest::isolate(),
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
    let child = FunctionTemplate::make(
        CcTest::isolate(),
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
    FunctionTemplate::inherit(Local::<FunctionTemplate>::arrow(&raw const child), parent);
    add_interceptor(child, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Child".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const child),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(
        c"var child = new Child;function setAge(i){ child.age = i; };for(var i = 20000; i >= 9999; i--) setAge(i);"
            .as_ptr(),
    );
    // All i >= 10000 go to child's own property.
    expect_int32(c"child.age".as_ptr(), 10000);
    // The last i goes to the interceptor.
    expect_int32(c"child.interceptor_age".as_ptr(), 9999);
}

pub static REGISTER_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_switch_from_property_to_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR.p(),
        Some(test_switch_from_property_to_interceptor),
        c"SwitchFromPropertyToInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_switch_from_property_to_interceptor() {
    CcTest::construct(
        REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR.p(),
        Some(test_switch_from_property_to_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"SwitchFromPropertyToInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SWITCH_FROM_PROPERTY_TO_INTERCEPTOR.p());
}

pub static INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED: rt::Global<bool> = rt::Global::zeroed();

pub unsafe fn interceptor_for_hidden_properties(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    *INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p() = true;
    Intercepted::No
}

pub unsafe fn interceptor_for_hidden_properties_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_for_hidden_properties(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn test_no_side_effect_property_handler() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(empty_interceptor_getter_plain),
            Some(empty_interceptor_setter_plain),
            Some(empty_interceptor_query_plain),
            Some(empty_interceptor_deleter_plain),
            Some(empty_interceptor_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(object),
    ));
    check!(evaluate_global(isolate, v8_str(c"obj.x".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"obj.x = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"'x' in obj".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"'x' in obj\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    check!(evaluate_global(isolate, v8_str(c"delete obj.x".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Wrap the variable declaration since declaring globals is a side effect.
    check!(evaluate_global(isolate, v8_str(c"(function() { for (var p in obj) ; })()".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"(function() { for (var p in obj) ; })()\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    // Side-effect-free version.
    let templ2 = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ2),
        &NamedPropertyHandlerConfiguration::new(
            Some(empty_interceptor_getter_plain),
            Some(empty_interceptor_setter_plain),
            Some(empty_interceptor_query_plain),
            Some(empty_interceptor_deleter_plain),
            Some(empty_interceptor_enumerator),
            Local::<Data>::from_local_value(Local::<Value>::new()),
            property_handler_flags::HAS_NO_SIDE_EFFECT,
        ),
    );
    let object2 = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ2),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj2".as_ptr())),
        Local::<Value>::from_local_object(object2),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
        isolate,
        v8_str(c"obj2.x".as_ptr()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ));
    check!(evaluate_global(isolate, v8_str(c"obj2.x = 1".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"obj2.x = 1\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
        isolate,
        v8_str(c"'x' in obj2".as_ptr()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ));
    check!(evaluate_global(isolate, v8_str(c"delete obj2.x".as_ptr()), EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect, false).is_empty(), c"v8::debug::EvaluateGlobal( isolate, v8_str(\"delete obj2.x\"), v8::debug::EvaluateGlobalMode::kDisableBreaksAndThrowOnSideEffect) .IsEmpty()");
    MaybeLocal::<Value>::to_local_checked(&mut evaluate_global(
        isolate,
        v8_str(c"(function() { for (var p in obj2) ; })()".as_ptr()),
        EvaluateGlobalMode::DisableBreaksAndThrowOnSideEffect,
        false,
    ));
}

pub static REGISTER_NO_SIDE_EFFECT_PROPERTY_HANDLER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_no_side_effect_property_handler() {
    RegisterThreadedTest::construct(
        REGISTER_NO_SIDE_EFFECT_PROPERTY_HANDLER.p(),
        Some(test_no_side_effect_property_handler),
        c"NoSideEffectPropertyHandler".as_ptr(),
    );
}

pub static REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_no_side_effect_property_handler() {
    CcTest::construct(
        REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER.p(),
        Some(test_no_side_effect_property_handler),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NoSideEffectPropertyHandler".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NO_SIDE_EFFECT_PROPERTY_HANDLER.p());
}

pub unsafe fn test_hidden_properties_with_interceptors() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _scope = rt::scoped(HandleScope::new(isolate));
    *INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p() = false;
    let key = Private::make(isolate, v8_str(c"api-test::hidden-key".as_ptr()));
    // Associate an interceptor with an object and start setting hidden values.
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
    let instance_templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const fun_templ));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_for_hidden_properties_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(context),
    ));
    let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const function),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set_private(
            Local::<Object>::arrow(&raw const obj),
            LocalContext::local(context),
            key,
            Local::<Value>::from_local_integer(Integer::make(isolate, 2302))
        )),
        c"obj->SetPrivate(context.local(), key, v8::Integer::New(isolate, 2302)) .FromJust()"
    );
    check_eq!(
        2302,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_private(
                Local::<Object>::arrow(&raw const obj),
                LocalContext::local(context),
                key
            ))),
            LocalContext::local(context)
        )),
        c"2302 == obj->GetPrivate(context.local(), key) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()"
    );
    check!(!*INTERCEPTOR_FOR_HIDDEN_PROPERTIES_CALLED.p(), c"!interceptor_for_hidden_properties_called");
}

pub static REGISTER_HIDDEN_PROPERTIES_WITH_INTERCEPTORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_hidden_properties_with_interceptors() {
    RegisterThreadedTest::construct(
        REGISTER_HIDDEN_PROPERTIES_WITH_INTERCEPTORS.p(),
        Some(test_hidden_properties_with_interceptors),
        c"HiddenPropertiesWithInterceptors".as_ptr(),
    );
}

pub static REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_hidden_properties_with_interceptors() {
    CcTest::construct(
        REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS.p(),
        Some(test_hidden_properties_with_interceptors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"HiddenPropertiesWithInterceptors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HIDDEN_PROPERTIES_WITH_INTERCEPTORS.p());
}

pub unsafe fn x_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    x_property_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn x_property_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Value::is_undefined(Local::<Value>::arrow(
            &PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_value()
        )),
        c"info.DataV2().As<v8::Value>()->IsUndefined()"
    );
    ReturnValue::<Value>::set_local::<Name>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), property);
    Intercepted::Yes
}

pub unsafe fn test_named_interceptor_property_read() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(x_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let script = v8_compile_str(c"obj.x".as_ptr());
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            LocalContext::local(context),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Value>::arrow(&raw const result),
                LocalContext::local(context),
                Local::<Value>::from_local(v8_str(c"x".as_ptr()))
            )),
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
}

pub static REGISTER_NAMED_INTERCEPTOR_PROPERTY_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_property_read() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_INTERCEPTOR_PROPERTY_READ.p(),
        Some(test_named_interceptor_property_read),
        c"NamedInterceptorPropertyRead".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_property_read() {
    CcTest::construct(
        REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ.p(),
        Some(test_named_interceptor_property_read),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorPropertyRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_PROPERTY_READ.p());
}

pub unsafe fn test_named_interceptor_dictionary_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(x_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    // Create an object with a named interceptor.
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let script = v8_compile_str(c"interceptor_obj.x".as_ptr());
    for _ in 0..10i32 {
        let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&raw const script),
            LocalContext::local(context),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Value>::arrow(&raw const result),
                LocalContext::local(context),
                Local::<Value>::from_local(v8_str(c"x".as_ptr()))
            )),
            c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Create a slow case object and a function accessing a property in
    // that slow case object (with dictionary probing in generated
    // code). Then force object with a named interceptor into slow-case,
    // pass it to the function, and check that the interceptor is called
    // instead of accessing the local property.
    let result = compile_run_str(c"function get_x(o) { return o.x; };var obj = { x : 42, y : 0 };delete obj.y;for (var i = 0; i < 10; i++) get_x(obj);interceptor_obj.x = 42;interceptor_obj.y = 10;delete interceptor_obj.y;for (var i = 0; i < 10; i++) get_x(interceptor_obj);".as_ptr());
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(context),
            Local::<Value>::from_local(v8_str(c"x".as_ptr()))
        )),
        c"result->Equals(context.local(), v8_str(\"x\")).FromJust()"
    );
}

pub static REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_dictionary_ic() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC.p(),
        Some(test_named_interceptor_dictionary_ic),
        c"NamedInterceptorDictionaryIC".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_dictionary_ic() {
    CcTest::construct(
        REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC.p(),
        Some(test_named_interceptor_dictionary_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorDictionaryIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC.p());
}

pub unsafe fn test_named_interceptor_dictionary_ic_multiple_context() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context1 = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    Context::enter(Local::<Context>::arrow(&raw const context1));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(x_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    // Create an object with a named interceptor.
    let object = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        context1,
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context1))),
        context1,
        Local::<Value>::from_local(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::from_local_object(object),
    ));
    // Force the object into the slow case.
    compile_run_str(c"interceptor_obj.y = 0;delete interceptor_obj.y;".as_ptr());
    Context::exit(Local::<Context>::arrow(&raw const context1));
    {
        // Introduce the object into a different context.
        // Repeat named loads to exercise ICs.
        rt::object!(
            context2 = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(context2))),
            LocalContext::local(context2),
            Local::<Value>::from_local(v8_str(c"interceptor_obj".as_ptr())),
            Local::<Value>::from_local_object(object),
        ));
        let result = compile_run_str(c"function get_x(o) { return o.x; }interceptor_obj.x = 42;for (var i=0; i != 10; i++) {  get_x(interceptor_obj);}get_x(interceptor_obj)".as_ptr());
        // Check that the interceptor was actually invoked.
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Value>::arrow(&raw const result),
                LocalContext::local(context2),
                Local::<Value>::from_local(v8_str(c"x".as_ptr()))
            )),
            c"result->Equals(context2.local(), v8_str(\"x\")).FromJust()"
        );
    }
    // Return to the original context and force some object to the slow case
    // to cause the NormalizedMapCache to verify.
    Context::enter(Local::<Context>::arrow(&raw const context1));
    compile_run_str(c"var obj = { x : 0 }; delete obj.x;".as_ptr());
    Context::exit(Local::<Context>::arrow(&raw const context1));
}

pub static REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_dictionary_ic_multiple_context() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p(),
        Some(test_named_interceptor_dictionary_ic_multiple_context),
        c"NamedInterceptorDictionaryICMultipleContext".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_dictionary_ic_multiple_context() {
    CcTest::construct(
        REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p(),
        Some(test_named_interceptor_dictionary_ic_multiple_context),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorDictionaryICMultipleContext".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_DICTIONARY_IC_MULTIPLE_CONTEXT.p());
}

pub unsafe fn set_x_on_prototype_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    set_x_on_prototype_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn set_x_on_prototype_getter(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    // Set x on the prototype object and do not handle the get request.
    let proto = Object::get_prototype(Local::<Object>::arrow(&PropertyCallbackInfo::<Value>::holder(info)));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&proto.as_()),
        Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
        Local::<Value>::from_local(v8_str(c"x".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Value>::get_isolate(info), 23)),
    ));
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
    let instance_template =
        FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const function_template));
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_template),
        &NamedPropertyHandlerConfiguration::new(
            Some(set_x_on_prototype_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"F".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const function_template),
                LocalContext::local(context),
            ),
        )),
    ));
    // Create an instance of F and introduce a map transition for x.
    compile_run_str(c"var o = new F(); o.x = 23;".as_ptr());
    // Create an instance of F and invoke the getter. The result should be 23.
    let result = compile_run_str(c"o = new F(); o.x".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(context)
        )),
        c"23 == result->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NAMED_INTERCEPTOR_MAP_TRANSITION_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_interceptor_map_transition_read() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_INTERCEPTOR_MAP_TRANSITION_READ.p(),
        Some(test_named_interceptor_map_transition_read),
        c"NamedInterceptorMapTransitionRead".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_interceptor_map_transition_read() {
    CcTest::construct(
        REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ.p(),
        Some(test_named_interceptor_map_transition_read),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedInterceptorMapTransitionRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_INTERCEPTOR_MAP_TRANSITION_READ.p());
}

pub unsafe fn indexed_property_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if index == 37 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_local::<Number>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            v8_num(625.0),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_property_getter(p0, p1) as u32
}

pub unsafe fn indexed_property_setter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if index == 39 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_property_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    indexed_property_setter(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn test_indexed_interceptor_with_indexed_accessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(indexed_property_getter_plain),
            Some(indexed_property_setter_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let getter_script = v8_compile_str(c"obj.__defineGetter__(\"3\", function(){return 5;});obj[3];".as_ptr());
    let setter_script =
        v8_compile_str(c"obj.__defineSetter__(\"17\", function(val){this.foo = val;});obj[17] = 23;obj.foo;".as_ptr());
    let interceptor_setter_script = v8_compile_str(
        c"obj.__defineSetter__(\"39\", function(val){this.foo = \"hit\";});obj[39] = 47;obj.foo;".as_ptr(),
    ); // This setter should not run, due to the interceptor.
    let interceptor_getter_script = v8_compile_str(c"obj[37];".as_ptr());
    let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const getter_script),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(5.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(5)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const setter_script),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(23.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const interceptor_setter_script),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(23.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(23)->Equals(context.local(), result).FromJust()"
    );
    result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const interceptor_getter_script),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(625.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(625)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_indexed_accessor() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR.p(),
        Some(test_indexed_interceptor_with_indexed_accessor),
        c"IndexedInterceptorWithIndexedAccessor".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_indexed_accessor() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR.p(),
        Some(test_indexed_interceptor_with_indexed_accessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithIndexedAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_INDEXED_ACCESSOR.p());
}

pub unsafe fn unboxed_double_indexed_property_getter(
    index: u32,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    if index < 25 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_local::<Number>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            v8_num(index as f64),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn unboxed_double_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    unboxed_double_indexed_property_getter(p0, p1) as u32
}

pub unsafe fn unboxed_double_indexed_property_setter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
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
    unboxed_double_indexed_property_setter(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn unboxed_double_indexed_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
    // Force the list of returned keys to be stored in a FastDoubleArray.
    let indexed_property_names_script = v8_compile_str(
        c"keys = new Array(); keys[125000] = 1;for(i = 0; i < 80000; i++) { keys[i] = i; };keys.length = 25; keys;"
            .as_ptr(),
    );
    let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const indexed_property_names_script),
        Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info)),
    ));
    ReturnValue::<Array>::set_local::<Array>(
        &mut PropertyCallbackInfo::<Array>::get_return_value(info),
        result.as_array(),
    );
}

/// Make sure that the interceptor code in the runtime properly handles
/// merging property name lists for double-array-backed arrays.
pub unsafe fn test_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(unboxed_double_indexed_property_getter_plain),
            Some(unboxed_double_indexed_property_setter_plain),
            None,
            None,
            Some(unboxed_double_indexed_property_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // When obj is created, force it to be Stored in a FastDoubleArray.
    let create_unboxed_double_script = v8_compile_str(c"obj[125000] = 1; for(i = 0; i < 80000; i+=2) { obj[i] = i; } key_count = 0; for (x in obj) {key_count++;};obj;".as_ptr());
    let mut result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const create_unboxed_double_script),
        LocalContext::local(context),
    ));
    check!(Maybe::<bool>::from_just_mut(&mut Object::has_real_indexed_property(Local::<Object>::arrow(&MaybeLocal::<Object>::to_local_checked(&mut Value::to_object(Local::<Value>::arrow(&raw const result), LocalContext::local(context)))), LocalContext::local(context), 2000)), c"result->ToObject(context.local()) .ToLocalChecked() ->HasRealIndexedProperty(context.local(), 2000) .FromJust()");
    let key_count_check = v8_compile_str(c"key_count;".as_ptr());
    result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&raw const key_count_check),
        LocalContext::local(context),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(40013.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(40013)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p(),
        Some(test_indexed_interceptor_unboxed_double_with_indexed_accessor),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_unboxed_double_with_indexed_accessor() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p(),
        Some(test_indexed_interceptor_unboxed_double_with_indexed_accessor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorUnboxedDoubleWithIndexedAccessor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_UNBOXED_DOUBLE_WITH_INDEXED_ACCESSOR.p());
}

pub unsafe fn identity_indexed_property_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ReturnValue::<Value>::set_u32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), index);
    Intercepted::Yes
}

pub unsafe fn identity_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    identity_indexed_property_getter(p0, p1) as u32
}

pub unsafe fn test_indexed_interceptor_with_get_own_property_descriptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Check fast object case.
    let fast_case_code: *const i8 = c"Object.getOwnPropertyDescriptor(obj, 0).value.toString()".as_ptr();
    expect_string(fast_case_code, c"0".as_ptr());
    // Check slow case.
    let slow_case_code: *const i8 =
        c"obj.x = 1; delete obj.x;Object.getOwnPropertyDescriptor(obj, 1).value.toString()".as_ptr();
    expect_string(slow_case_code, c"1".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_get_own_property_descriptor() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p(),
        Some(test_indexed_interceptor_with_get_own_property_descriptor),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_get_own_property_descriptor() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p(),
        Some(test_indexed_interceptor_with_get_own_property_descriptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithGetOwnPropertyDescriptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_GET_OWN_PROPERTY_DESCRIPTOR.p());
}

pub unsafe fn test_indexed_interceptor_with_no_setter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let code: *const i8 = c"try {  obj[0] = 239;  for (var i = 0; i < 100; i++) {    var v = obj[0];    if (v != 0) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NO_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_no_setter() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_NO_SETTER.p(),
        Some(test_indexed_interceptor_with_no_setter),
        c"IndexedInterceptorWithNoSetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NO_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_no_setter() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NO_SETTER.p(),
        Some(test_indexed_interceptor_with_no_setter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNoSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_access_check_callback(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        Some(access_always_blocked_plain),
        Local::<Value>::new(),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"var result = 'PASSED';for (var i = 0; i < 100; i++) {  try {    var v = obj[0];    result = 'Wrong value ' + v + ' at iteration ' + i;    break;  } catch (e) {    /* pass */  }}result".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_accessor_check() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK.p(),
        Some(test_indexed_interceptor_with_accessor_check),
        c"IndexedInterceptorWithAccessorCheck".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_accessor_check() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK.p(),
        Some(test_indexed_interceptor_with_accessor_check),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithAccessorCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_ACCESSOR_CHECK.p());
}

pub unsafe fn test_indexed_interceptor_with_different_indices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var v = obj[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_different_indices() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p(),
        Some(test_indexed_interceptor_with_different_indices),
        c"IndexedInterceptorWithDifferentIndices".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_different_indices() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p(),
        Some(test_indexed_interceptor_with_different_indices),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithDifferentIndices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_DIFFERENT_INDICES.p());
}

pub unsafe fn test_indexed_interceptor_with_negative_indices() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 25) {       key = -1;       expected = undefined;    }    if (i == 50) {       /* probe minimal Smi number on 32-bit platforms */       key = -(1 << 30);       expected = undefined;    }    if (i == 75) {       /* probe minimal Smi number on 64-bit platforms */       key = 1 << 31;       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_negative_indices() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES.p(),
        Some(test_indexed_interceptor_with_negative_indices),
        c"IndexedInterceptorWithNegativeIndices".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_negative_indices() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES.p(),
        Some(test_indexed_interceptor_with_negative_indices),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNegativeIndices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NEGATIVE_INDICES.p());
}

pub unsafe fn test_indexed_interceptor_with_not_smi_lookup() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"try {  for (var i = 0; i < 100; i++) {    var expected = i;    var key = i;    if (i == 50) {       key = 'foobar';       expected = undefined;    }    var v = obj[key];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_with_not_smi_lookup() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP.p(),
        Some(test_indexed_interceptor_with_not_smi_lookup),
        c"IndexedInterceptorWithNotSmiLookup".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_with_not_smi_lookup() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP.p(),
        Some(test_indexed_interceptor_with_not_smi_lookup),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorWithNotSmiLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_WITH_NOT_SMI_LOOKUP.p());
}

pub unsafe fn test_indexed_interceptor_going_megamorphic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 50) {       obj = {50: 'foobar'};       expected = 'foobar';    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 50) obj = original;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_going_megamorphic() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC.p(),
        Some(test_indexed_interceptor_going_megamorphic),
        c"IndexedInterceptorGoingMegamorphic".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_going_megamorphic() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC.p(),
        Some(test_indexed_interceptor_going_megamorphic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorGoingMegamorphic".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_GOING_MEGAMORPHIC.p());
}

pub unsafe fn test_indexed_interceptor_receiver_turning_smi() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"var original = obj;try {  for (var i = 0; i < 100; i++) {    var expected = i;    if (i == 5) {       obj = 239;       expected = undefined;    }    var v = obj[i];    if (v != expected) throw 'Wrong value ' + v + ' at iteration ' + i;    if (i == 5) obj = original;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_receiver_turning_smi() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI.p(),
        Some(test_indexed_interceptor_receiver_turning_smi),
        c"IndexedInterceptorReceiverTurningSmi".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_receiver_turning_smi() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI.p(),
        Some(test_indexed_interceptor_receiver_turning_smi),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorReceiverTurningSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_RECEIVER_TURNING_SMI.p());
}

pub unsafe fn test_indexed_interceptor_on_proto() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            Some(identity_indexed_property_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let code: *const i8 = c"var o = {__proto__: obj};try {  for (var i = 0; i < 100; i++) {    var v = o[i];    if (v != i) throw 'Wrong value ' + v + ' at iteration ' + i;  }  'PASSED'} catch(e) {  e}".as_ptr();
    expect_string(code, c"PASSED".as_ptr());
}

pub static REGISTER_INDEXED_INTERCEPTOR_ON_PROTO: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_on_proto() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_ON_PROTO.p(),
        Some(test_indexed_interceptor_on_proto),
        c"IndexedInterceptorOnProto".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_on_proto() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO.p(),
        Some(test_indexed_interceptor_on_proto),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorOnProto".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_ON_PROTO.p());
}

pub unsafe fn check_indexed_interceptor_has_ic(
    getter: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32>,
    query: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> u32>,
    source: *const i8,
    expected: i32,
) {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            getter,
            None,
            query,
            None,
            None,
            Local::<Data>::from_local(v8_str(c"data".as_ptr())),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(source);
    check_eq!(
        expected,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"expected == value->Int32Value(context.local()).FromJust()"
    );
}

pub static INDEXED_QUERY_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn indexed_query_callback(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    *INDEXED_QUERY_COUNTER.p() = (*INDEXED_QUERY_COUNTER.p()).wrapping_add(1);
    Intercepted::No
}

pub unsafe fn indexed_query_callback_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    indexed_query_callback(p0, p1) as u32
}

pub unsafe fn index_has_ic_query_absent(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // The request is not intercepted so don't call ApiTestFuzzer::fuzz() here.
    let isolate = CcTest::isolate();
    let _cmp = cmp_eq_impl_ptr_ptr::<Isolate>(isolate, PropertyCallbackInfo::<Integer>::get_isolate(info));
    rt::check!(_cmp, v8_fatal, c"isolate == info.GetIsolate()");
    // TODO(ishell): the PropertyAttributes::ABSENT is not exposed in the Api,
    // so it can't be officially returned. We should fix the tests instead.
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), ABSENT as i32);
    Intercepted::No
}

pub unsafe fn index_has_ic_query_absent_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    index_has_ic_query_absent(p0, p1) as u32
}

pub unsafe fn test_indexed_interceptor_has_ic() {
    *INDEXED_QUERY_COUNTER.p() = 0;
    check_indexed_interceptor_has_ic(
        None,
        Some(indexed_query_callback_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  i in o;}".as_ptr(),
        0,
    );
    check_eq!(1000, *INDEXED_QUERY_COUNTER.p(), c"1000 == indexed_query_counter");
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC.p(),
        Some(test_indexed_interceptor_has_ic),
        c"IndexedInterceptorHasIC".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC.p(),
        Some(test_indexed_interceptor_has_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_absent() {
    // has_ic_query<uint32_t, v8::internal::ABSENT>,
    check_indexed_interceptor_has_ic(
        None,
        Some(index_has_ic_query_absent_plain),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        0,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_absent() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p(),
        Some(test_indexed_interceptor_has_ic_query_absent),
        c"IndexedInterceptorHasICQueryAbsent".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_absent() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p(),
        Some(test_indexed_interceptor_has_ic_query_absent),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryAbsent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_ABSENT.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_none() {
    check_indexed_interceptor_has_ic(
        None,
        Some(has_ic_query_plain_u32_none),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        1000,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_none() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE.p(),
        Some(test_indexed_interceptor_has_ic_query_none),
        c"IndexedInterceptorHasICQueryNone".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_none() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE.p(),
        Some(test_indexed_interceptor_has_ic_query_none),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryNone".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_NONE.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_getter() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        None,
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        1000,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_getter() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC_GETTER.p(),
        Some(test_indexed_interceptor_has_ic_getter),
        c"IndexedInterceptorHasICGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_getter() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER.p(),
        Some(test_indexed_interceptor_has_ic_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_GETTER.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_getter() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        Some(has_ic_query_plain_u32_absent),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        0,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_getter() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER.p(),
        Some(test_indexed_interceptor_has_ic_query_getter),
        c"IndexedInterceptorHasICQueryGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_getter() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER.p(),
        Some(test_indexed_interceptor_has_ic_query_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_GETTER.p());
}

pub unsafe fn test_indexed_interceptor_has_ic_query_toggle() {
    check_indexed_interceptor_has_ic(
        Some(identity_indexed_property_getter_plain),
        Some(has_ic_query_toggle_plain_u32),
        c"var result = 0;for (var i = 0; i < 1000; i++) {  if (i in o) ++result;}".as_ptr(),
        500,
    );
}

pub static REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_indexed_interceptor_has_ic_query_toggle() {
    RegisterThreadedTest::construct(
        REGISTER_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p(),
        Some(test_indexed_interceptor_has_ic_query_toggle),
        c"IndexedInterceptorHasICQueryToggle".as_ptr(),
    );
}

pub static REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_indexed_interceptor_has_ic_query_toggle() {
    CcTest::construct(
        REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p(),
        Some(test_indexed_interceptor_has_ic_query_toggle),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"IndexedInterceptorHasICQueryToggle".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INDEXED_INTERCEPTOR_HAS_IC_QUERY_TOGGLE.p());
}

pub unsafe fn no_block_getter_x(name: Local<Name>, p2: *const PropertyCallbackInfo<Value>) -> Intercepted {
    Intercepted::No
}

pub unsafe fn no_block_getter_x_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    no_block_getter_x(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn no_block_getter_i(index: u32, p2: *const PropertyCallbackInfo<Value>) -> Intercepted { Intercepted::No }

pub unsafe fn no_block_getter_i_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    no_block_getter_i(p0, p1) as u32
}

pub unsafe fn p_deleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const name) as *const Value,
        Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info)),
        Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
    )) {
        return Intercepted::No;
    }
    // Intercepted, but property deletion failed.
    ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
    Intercepted::Yes
}

pub unsafe fn p_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    p_deleter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn i_deleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    if index != 2 {
        return Intercepted::No;
    }
    // Intercepted, but property deletion failed.
    ReturnValue::<Boolean>::set_bool(&mut PropertyCallbackInfo::<Boolean>::get_return_value(info), false);
    Intercepted::Yes
}

pub unsafe fn i_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 { i_deleter(p0, p1) as u32 }

pub unsafe fn test_deleter() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            Some(p_deleter_plain),
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(no_block_getter_i_plain),
            None,
            None,
            Some(i_deleter_plain),
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"k".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"k.foo = 'foo';k.bar = 'bar';k[2] = 2;k[4] = 4;".as_ptr());
    check!(
        Value::is_false(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"delete k.foo".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"delete k.foo\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    check!(
        Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"delete k.bar".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"delete k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&v8_compile_str(c"k.foo".as_ptr())), LocalContext::local(context)))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"foo".as_ptr())))), c"v8_compile(\"k.foo\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_str(\"foo\")) .FromJust()");
    check!(
        Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"k.bar".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"k.bar\") ->Run(context.local()) .ToLocalChecked() ->IsUndefined()"
    );
    check!(
        Value::is_false(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"delete k[2]".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"delete k[2]\") ->Run(context.local()) .ToLocalChecked() ->IsFalse()"
    );
    check!(
        Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"delete k[4]".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"delete k[4]\") ->Run(context.local()) .ToLocalChecked() ->IsTrue()"
    );
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&v8_compile_str(c"k[2]".as_ptr())), LocalContext::local(context)))), LocalContext::local(context), Local::<Value>::from_local_number(v8_num(2.0)))), c"v8_compile(\"k[2]\") ->Run(context.local()) .ToLocalChecked() ->Equals(context.local(), v8_num(2)) .FromJust()");
    check!(
        Value::is_undefined(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Script::run(
            Local::<Script>::arrow(&v8_compile_str(c"k[4]".as_ptr())),
            LocalContext::local(context)
        )))),
        c"v8_compile(\"k[4]\")->Run(context.local()).ToLocalChecked()->IsUndefined()"
    );
}

pub static REGISTER_DELETER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_deleter() {
    RegisterThreadedTest::construct(REGISTER_DELETER.p(), Some(test_deleter), c"Deleter".as_ptr());
}

pub static REGISTER_TEST_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_deleter() {
    CcTest::construct(
        REGISTER_TEST_DELETER.p(),
        Some(test_deleter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Deleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DELETER.p());
}

pub unsafe fn get_k(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info));
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
    )) || Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"bar".as_ptr())),
    )) || Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"baz".as_ptr())),
    )) {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_undefined(&mut PropertyCallbackInfo::<Value>::get_return_value(info));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn get_k_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    get_k(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn indexed_get_k(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if index == 0 || index == 1 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set_undefined(&mut PropertyCallbackInfo::<Value>::get_return_value(info));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn indexed_get_k_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    indexed_get_k(p0, p1) as u32
}

pub unsafe fn named_enum(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 3);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0)),
            Local::<Value>::from_local(v8_str(c"foo".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1)),
            Local::<Value>::from_local(v8_str(c"bar".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 2)),
            Local::<Value>::from_local(v8_str(c"baz".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn indexed_enum(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 2);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0)),
            Local::<Value>::from_local(v8_str(c"0".as_ptr()))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"0\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1)),
            Local::<Value>::from_local(v8_str(c"1".as_ptr()))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"1\")) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn test_enumerators() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(get_k_plain),
            None,
            None,
            None,
            Some(named_enum),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(indexed_get_k_plain),
            None,
            None,
            None,
            Some(indexed_enum),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"k".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    let result = compile_run_str(c"k[10] = 0;k.a = 0;k[5] = 0;k.b = 0;k[4294967294] = 0;k.c = 0;k[4294967295] = 0;k.d = 0;k[140000] = 0;k.e = 0;k[30000000000] = 0;k.f = 0;var result = [];for (var prop in k) {  result.push(prop);}result".as_ptr()).as_array();
    // Check that we get all the property names returned including the
    // ones from the enumerators in the right order: indexed properties
    // in numerical order, indexed interceptor properties, named
    // properties in insertion order, named interceptor properties.
    // This order is not mandated by the spec, so this test is just
    // documenting our behavior.
    check_eq_2!(17, Array::length(Local::<Array>::arrow(&raw const result)), c"17u == result->Length()");
    // Indexed properties.
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"5".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 0)))))), c"v8_str(\"5\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 0)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"10".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 1)))))), c"v8_str(\"10\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 1)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"140000".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 2)))))), c"v8_str(\"140000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 2)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"4294967294".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 3)))))), c"v8_str(\"4294967294\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 3)) .ToLocalChecked()) .FromJust()");
    // Indexed Interceptor properties
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"0".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 4)))))), c"v8_str(\"0\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 4)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"1".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 5)))))), c"v8_str(\"1\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 5)) .ToLocalChecked()) .FromJust()");
    // Named properties in insertion order.
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"a".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 6)))))), c"v8_str(\"a\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 6)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"b".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 7)))))), c"v8_str(\"b\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 7)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"c".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 8)))))), c"v8_str(\"c\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 8)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"4294967295".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 9)))))), c"v8_str(\"4294967295\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 9)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"d".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 10)))))), c"v8_str(\"d\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 10)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"e".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 11)))))), c"v8_str(\"e\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 11)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"30000000000".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 12)))))), c"v8_str(\"30000000000\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 12)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"f".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 13)))))), c"v8_str(\"f\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 13)) .ToLocalChecked()) .FromJust()");
    // Named interceptor properties.
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"foo".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 14)))))), c"v8_str(\"foo\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 14)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"bar".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 15)))))), c"v8_str(\"bar\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 15)) .ToLocalChecked()) .FromJust()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<String>::arrow(&v8_str(c"baz".as_ptr())) as *const Value, LocalContext::local(context), MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Array>::arrow(&raw const result) as *mut Object, LocalContext::local(context), Local::<Value>::from_local_integer(Integer::make(isolate, 16)))))), c"v8_str(\"baz\") ->Equals(context.local(), result->Get(context.local(), v8::Integer::New(isolate, 16)) .ToLocalChecked()) .FromJust()");
}

pub static REGISTER_ENUMERATORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_enumerators() {
    RegisterThreadedTest::construct(REGISTER_ENUMERATORS.p(), Some(test_enumerators), c"Enumerators".as_ptr());
}

pub static REGISTER_TEST_ENUMERATORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators() {
    CcTest::construct(
        REGISTER_TEST_ENUMERATORS.p(),
        Some(test_enumerators),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Enumerators".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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

pub unsafe fn interceptor_call_ic_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local_name(name)
        )),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::set(&mut PropertyCallbackInfo::<Value>::get_return_value(info), CALL_IC_FUNCTION_GLOBAL.p());
    Intercepted::Yes
}

pub unsafe fn interceptor_call_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter(rt::same_bytes(p0), p1) as u32
}

/// This test should hit the call IC for the interceptor case.
pub unsafe fn test_interceptor_call_ic() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_call_ic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function f(x) { return x + 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function,
    );
    let value = compile_run_str(c"var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(41);}".as_ptr());
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_CALL_IC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC.p(),
        Some(test_interceptor_call_ic),
        c"InterceptorCallIC".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC.p(),
        Some(test_interceptor_call_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC.p());
}

/// This test checks that if interceptor doesn't provide
/// a value, we can fetch regular value.
pub unsafe fn test_interceptor_call_ic_sees_others() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(
        c"o.x = function f(x) { return x + 1; };var result = 0;for (var i = 0; i < 7; i++) {  result = o.x(41);}"
            .as_ptr(),
    );
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_SEES_OTHERS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_sees_others() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_SEES_OTHERS.p(),
        Some(test_interceptor_call_ic_sees_others),
        c"InterceptorCallICSeesOthers".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_sees_others() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS.p(),
        Some(test_interceptor_call_ic_sees_others),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICSeesOthers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_SEES_OTHERS.p());
}

pub static CALL_IC_FUNCTION4_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function4_global() {
    rt::at_exit!(CALL_IC_FUNCTION4_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter4(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local_name(name)
        )),
        c"v8_str(\"x\") ->Equals(info.GetIsolate()->GetCurrentContext(), name) .FromJust()"
    );
    ReturnValue::<Value>::set(&mut PropertyCallbackInfo::<Value>::get_return_value(info), CALL_IC_FUNCTION4_GLOBAL.p());
    Intercepted::Yes
}

pub unsafe fn interceptor_call_ic_getter4_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter4(rt::same_bytes(p0), p1) as u32
}

/// This test checks that if interceptor provides a function,
/// even if we cached shadowed variant, interceptor's function
/// is invoked
pub unsafe fn test_interceptor_call_ic_cacheable_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_call_ic_getter4_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function4 = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION4_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function4,
    );
    let value = compile_run_str(c"Object.getPrototypeOf(o).x = function(x) { return x + 1; };var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    check_eq!(
        41,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION4_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_cacheable_not_needed() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED.p(),
        Some(test_interceptor_call_ic_cacheable_not_needed),
        c"InterceptorCallICCacheableNotNeeded".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_cacheable_not_needed() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED.p(),
        Some(test_interceptor_call_ic_cacheable_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICCacheableNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHEABLE_NOT_NEEDED.p());
}

/// Test the case when we stored cacheable lookup into
/// a stub, but it got invalidated later on
pub unsafe fn test_interceptor_call_ic_invalidated_cacheable() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = function(x) { return x + 1; };for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    check_eq!(
        41 * 7,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_cacheable() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE.p(),
        Some(test_interceptor_call_ic_invalidated_cacheable),
        c"InterceptorCallICInvalidatedCacheable".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_cacheable() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE.p(),
        Some(test_interceptor_call_ic_invalidated_cacheable),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedCacheable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CACHEABLE.p());
}

/// This test checks that if interceptor doesn't provide a function,
/// cached constant function is used
pub unsafe fn test_interceptor_call_ic_constant_function_used() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    check_eq!(
        43,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"43 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_used() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED.p(),
        Some(test_interceptor_call_ic_constant_function_used),
        c"InterceptorCallICConstantFunctionUsed".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_used() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED.p(),
        Some(test_interceptor_call_ic_constant_function_used),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionUsed".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_USED.p());
}

pub static CALL_IC_FUNCTION5_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function5_global() {
    rt::at_exit!(CALL_IC_FUNCTION5_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter5(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local_name(name),
    )) {
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            CALL_IC_FUNCTION5_GLOBAL.p(),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_call_ic_getter5_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter5(rt::same_bytes(p0), p1) as u32
}

/// This test checks that if interceptor provides a function,
/// even if we cached constant function, interceptor's function
/// is invoked
pub unsafe fn test_interceptor_call_ic_constant_function_not_needed() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_call_ic_getter5_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function5 = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION5_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function5,
    );
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;var result = 0;for (var i = 0; i < 1000; i++) {  result = o.x(42);}".as_ptr());
    check_eq!(
        41,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION5_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_not_needed() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p(),
        Some(test_interceptor_call_ic_constant_function_not_needed),
        c"InterceptorCallICConstantFunctionNotNeeded".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_not_needed() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p(),
        Some(test_interceptor_call_ic_constant_function_not_needed),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionNotNeeded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED.p());
}

pub static CALL_IC_FUNCTION6_GLOBAL: rt::Global<Global<Value>> = rt::Global::zeroed();

pub unsafe fn start_call_ic_function6_global() {
    rt::at_exit!(CALL_IC_FUNCTION6_GLOBAL.p());
}

pub unsafe fn interceptor_call_ic_getter6(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local_name(name),
    )) {
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            CALL_IC_FUNCTION6_GLOBAL.p(),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_call_ic_getter6_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_call_ic_getter6(rt::same_bytes(p0), p1) as u32
}

/// Same test as above, except the code is wrapped in a function
/// to test the optimized compiler.
pub unsafe fn test_interceptor_call_ic_constant_function_not_needed_wrapped() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_call_ic_getter6_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let call_ic_function6 = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION6_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function6,
    );
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.x = inc;function test() {  var result = 0;  for (var i = 0; i < 1000; i++) {    result = o.x(42);  }  return result;};%PrepareFunctionForOptimization(test);test();test();test();%OptimizeFunctionOnNextCall(test);test()".as_ptr());
    check_eq!(
        41,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 == value->Int32Value(context.local()).FromJust()"
    );
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION6_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_constant_function_not_needed_wrapped() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p(),
        Some(test_interceptor_call_ic_constant_function_not_needed_wrapped),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_constant_function_not_needed_wrapped() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p(),
        Some(test_interceptor_call_ic_constant_function_not_needed_wrapped),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICConstantFunctionNotNeededWrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_CONSTANT_FUNCTION_NOT_NEEDED_WRAPPED.p());
}

/// Test the case when we stored constant function into
/// a stub, but it got invalidated later on
pub unsafe fn test_interceptor_call_ic_invalidated_constant_function() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);proto1 = new Object();proto2 = new Object();o.__proto__ = proto1;proto1.__proto__ = proto2;proto2.y = inc;for (var i = 0; i < 7; i++) {  o.y(42);}proto1.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    check_eq!(
        41 * 7,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_constant_function() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION.p(),
        Some(test_interceptor_call_ic_invalidated_constant_function),
        c"InterceptorCallICInvalidatedConstantFunction".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_constant_function() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION.p(),
        Some(test_interceptor_call_ic_invalidated_constant_function),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedConstantFunction".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    // Invoke it many times to compile a stub
    let value = compile_run_str(c"function inc(x) { return x + 1; };inc(1);o.__proto__ = this;this.__proto__.y = inc;for (var i = 0; i < 7; i++) {  if (o.y(42) != 43) throw 'oops: ' + o.y(42);}this.y = function(x) { return x - 1; };var result = 0;for (var i = 0; i < 7; i++) {  result += o.y(42);}".as_ptr());
    check_eq!(
        41 * 7,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"41 * 7 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_invalidated_constant_function_via_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p(),
        Some(test_interceptor_call_ic_invalidated_constant_function_via_global),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_invalidated_constant_function_via_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p(),
        Some(test_interceptor_call_ic_invalidated_constant_function_via_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICInvalidatedConstantFunctionViaGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_CALL_IC_INVALIDATED_CONSTANT_FUNCTION_VIA_GLOBAL.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn test_interceptor_call_ic_cached_from_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    // Now it should be ICed and keep a reference to parseFloat.
    let value = compile_run_str(c"try {  o.__proto__ = this;  for (var i = 0; i < 10; i++) {    var v = o.parseFloat('239');    if (v != 239) throw v;  }  var result = 0;  for (var i = 0; i < 10; i++) {    result += o.parseFloat('239');  }  result} catch(e) {  e};".as_ptr());
    check_eq!(
        239 * 10,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"239 * 10 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_call_ic_cached_from_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL.p(),
        Some(test_interceptor_call_ic_cached_from_global),
        c"InterceptorCallICCachedFromGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_call_ic_cached_from_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_CALL_IC_CACHED_FROM_GLOBAL.p(),
        Some(test_interceptor_call_ic_cached_from_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorCallICCachedFromGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    ApiTestFuzzer::fuzz();
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
        Local::<Value>::from_local_name(name),
    )) {
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            KEYED_CALL_IC_FUNCTION_GLOBAL.p(),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_keyed_call_ic_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_keyed_call_ic_getter(rt::same_bytes(p0), p1) as u32
}

/// Test the case when we stored cacheable lookup into
/// a stub, but the function name changed (to another cacheable function).
pub unsafe fn test_interceptor_keyed_call_ic_key_change1() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"proto = new Object();proto.y = function(x) { return x + 1; };proto.z = function(x) { return x - 1; };o.__proto__ = proto;var result = 0;var method = 'y';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'z'; };  result += o[method](41);}".as_ptr());
    check_eq!(42 * 5 + 40 * 5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change1() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1.p(),
        Some(test_interceptor_keyed_call_ic_key_change1),
        c"InterceptorKeyedCallICKeyChange1".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change1() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE1.p(),
        Some(test_interceptor_keyed_call_ic_key_change1),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChange1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_keyed_call_ic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"proto1".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    let keyed_call_ic_function = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function f(x) { return x - 1; }; f".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        KEYED_CALL_IC_FUNCTION_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const keyed_call_ic_function,
    );
    compile_run_str(c"o = new Object();proto2 = new Object();o.y = function(x) { return x + 1; };proto2.y = function(x) { return x + 2; };o.__proto__ = proto1;proto1.__proto__ = proto2;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".as_ptr());
    check_eq!(42 * 5 + 40 * 5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    PersistentBase::<Value>::reset(KEYED_CALL_IC_FUNCTION_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change2() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2.p(),
        Some(test_interceptor_keyed_call_ic_key_change2),
        c"InterceptorKeyedCallICKeyChange2".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change2() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2.p(),
        Some(test_interceptor_keyed_call_ic_key_change2),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChange2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE2.p());
}

/// Same as InterceptorKeyedCallICKeyChange1 only the cacheable function sit
/// on the global object.
pub unsafe fn test_interceptor_keyed_call_ic_key_change_on_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"function inc(x) { return x + 1; };inc(1);function dec(x) { return x - 1; };dec(1);o.__proto__ = this;this.__proto__.x = inc;this.__proto__.y = dec;var result = 0;var method = 'x';for (var i = 0; i < 10; i++) {  if (i == 5) { method = 'y'; };  result += o[method](41);}".as_ptr());
    check_eq!(42 * 5 + 40 * 5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_key_change_on_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p(),
        Some(test_interceptor_keyed_call_ic_key_change_on_global),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_key_change_on_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p(),
        Some(test_interceptor_keyed_call_ic_key_change_on_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICKeyChangeOnGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_KEY_CHANGE_ON_GLOBAL.p());
}

/// Test the case when actual function to call sits on global object.
pub unsafe fn test_interceptor_keyed_call_ic_from_global() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"function len(x) { return x.length; };o.__proto__ = this;var m = 'parseFloat';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) {    m = 'len';    saved_result = result;  };  result = o[m]('239');}".as_ptr());
    check_eq!(3, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"3 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
    check_eq!(239, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"saved_result".as_ptr()))))), LocalContext::local(context))), c"239 == context->Global() ->Get(context.local(), v8_str(\"saved_result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_from_global() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL.p(),
        Some(test_interceptor_keyed_call_ic_from_global),
        c"InterceptorKeyedCallICFromGlobal".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_from_global() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL.p(),
        Some(test_interceptor_keyed_call_ic_from_global),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICFromGlobal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_FROM_GLOBAL.p());
}

/// Test the map transition before the interceptor.
pub unsafe fn test_interceptor_keyed_call_ic_map_change_before() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"proto".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"var o = new Object();o.__proto__ = proto;o.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { o.method = function(x) { return x - 1; }; };  result += o[m](41);}".as_ptr());
    check_eq!(42 * 5 + 40 * 5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_map_change_before() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p(),
        Some(test_interceptor_keyed_call_ic_map_change_before),
        c"InterceptorKeyedCallICMapChangeBefore".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_map_change_before() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p(),
        Some(test_interceptor_keyed_call_ic_map_change_before),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICMapChangeBefore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_BEFORE.p());
}

/// Test the map transition after the interceptor.
pub unsafe fn test_interceptor_keyed_call_ic_map_change_after() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ_o = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ_o),
        &NamedPropertyHandlerConfiguration::new(
            Some(no_block_getter_x_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"o".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const templ_o),
            LocalContext::local(context),
        ))),
    ));
    compile_run_str(c"var proto = new Object();o.__proto__ = proto;proto.method = function(x) { return x + 1; };var m = 'method';var result = 0;for (var i = 0; i < 10; i++) {  if (i == 5) { proto.method = function(x) { return x - 1; }; };  result += o[m](41);}".as_ptr());
    check_eq!(42 * 5 + 40 * 5, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))), LocalContext::local(context), Local::<Value>::from_local(v8_str(c"result".as_ptr()))))), LocalContext::local(context))), c"42 * 5 + 40 * 5 == context->Global() ->Get(context.local(), v8_str(\"result\")) .ToLocalChecked() ->Int32Value(context.local()) .FromJust()");
}

pub static REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_keyed_call_ic_map_change_after() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER.p(),
        Some(test_interceptor_keyed_call_ic_map_change_after),
        c"InterceptorKeyedCallICMapChangeAfter".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_keyed_call_ic_map_change_after() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER.p(),
        Some(test_interceptor_keyed_call_ic_map_change_after),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorKeyedCallICMapChangeAfter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_KEYED_CALL_IC_MAP_CHANGE_AFTER.p());
}

pub static INTERCEPTOR_CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_ref_error_getter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    if !*IS_BOOTSTRAPPING.p()
        && Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
            Local::<Value>::from_local_name(name),
        ))
        && {
            let v = *INTERCEPTOR_CALL_COUNT.p();
            *INTERCEPTOR_CALL_COUNT.p() = v.wrapping_add(1);
            v
        } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            CALL_IC_FUNCTION2_GLOBAL.p(),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_ref_error_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_ic_ref_error_getter(rt::same_bytes(p0), p1) as u32
}

/// This test should hit load and call ICs for the interceptor case.
/// Once in a while, the interceptor will reply that a property was not
/// found in which case we should get a reference error.
pub unsafe fn test_interceptor_ic_reference_errors() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_ic_ref_error_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    *IS_BOOTSTRAPPING.p() = true;
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    *IS_BOOTSTRAPPING.p() = false;
    let call_ic_function2 = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function h(x) { return x; }; h".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION2_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function2,
    );
    let mut value = compile_run_str(c"function f() {  for (var i = 0; i < 1000; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    *INTERCEPTOR_CALL_COUNT.p() = 0;
    value = compile_run_str(c"function g() {  for (var i = 0; i < 1000; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};g();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION2_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_IC_REFERENCE_ERRORS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_reference_errors() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_IC_REFERENCE_ERRORS.p(),
        Some(test_interceptor_ic_reference_errors),
        c"InterceptorICReferenceErrors".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_reference_errors() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS.p(),
        Some(test_interceptor_ic_reference_errors),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICReferenceErrors".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_REFERENCE_ERRORS.p());
}

pub static INTERCEPTOR_IC_EXCEPTION_GET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_exception_getter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    if *IS_BOOTSTRAPPING.p() {
        return Intercepted::No;
    }
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
        Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info)),
        Local::<Value>::from_local_name(name),
    )) && {
        *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p() = (*INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p()).wrapping_add(1);
        *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p()
    } < 20
    {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        ReturnValue::<Value>::set(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            CALL_IC_FUNCTION3_GLOBAL.p(),
        );
    }
    if *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p() == 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Isolate::throw_exception(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            Local::<Value>::from_local_number(v8_num(42.0)),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_exception_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    interceptor_ic_exception_getter(rt::same_bytes(p0), p1) as u32
}

/// Test interceptor load/call IC where the interceptor throws an
/// exception once in a while.
pub unsafe fn test_interceptor_ic_getter_exceptions() {
    *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_ic_exception_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    *IS_BOOTSTRAPPING.p() = true;
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    *IS_BOOTSTRAPPING.p() = false;
    let call_ic_function3 = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
        Local::<Script>::arrow(&v8_compile_str(c"function h(x) { return x; }; h".as_ptr())),
        LocalContext::local(context),
    ));
    PersistentBase::<Value>::reset_with_isolate(
        CALL_IC_FUNCTION3_GLOBAL.p() as *mut PersistentBase<Value>,
        isolate,
        &raw const call_ic_function3,
    );
    let mut value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    *INTERCEPTOR_IC_EXCEPTION_GET_COUNT.p() = 0;
    value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x(42); } catch(e) { return true; }  }  return false;};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
    PersistentBase::<Value>::reset(CALL_IC_FUNCTION3_GLOBAL.p() as *mut PersistentBase<Value>);
}

pub static REGISTER_INTERCEPTOR_IC_GETTER_EXCEPTIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_getter_exceptions() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_IC_GETTER_EXCEPTIONS.p(),
        Some(test_interceptor_ic_getter_exceptions),
        c"InterceptorICGetterExceptions".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_getter_exceptions() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS.p(),
        Some(test_interceptor_ic_getter_exceptions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICGetterExceptions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_GETTER_EXCEPTIONS.p());
}

pub static INTERCEPTOR_IC_EXCEPTION_SET_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn interceptor_ic_exception_setter(
    key: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p() = (*INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p()).wrapping_add(1);
    if *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p() > 20 {
        // Side effects are allowed only when the property is present or throws.
        ApiTestFuzzer::fuzz();
        Isolate::throw_exception(
            PropertyCallbackInfo::<Boolean>::get_isolate(info),
            Local::<Value>::from_local_number(v8_num(42.0)),
        );
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn interceptor_ic_exception_setter_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    interceptor_ic_exception_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

/// Test interceptor store IC where the interceptor throws an exception
/// once in a while.
pub unsafe fn test_interceptor_ic_setter_exceptions() {
    *INTERCEPTOR_IC_EXCEPTION_SET_COUNT.p() = 0;
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            Some(interceptor_ic_exception_setter_plain),
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(std::ptr::null_mut::<ExtensionConfiguration>(), templ, Local::<Value>::new())
    );
    let value = compile_run_str(c"function f() {  for (var i = 0; i < 100; i++) {    try { x = 42; } catch(e) { return true; }  }  return false;};f();".as_ptr());
    check!(Value::boolean_value(Local::<Value>::arrow(&raw const value), isolate), c"value->BooleanValue(isolate)");
}

pub static REGISTER_INTERCEPTOR_IC_SETTER_EXCEPTIONS: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_interceptor_ic_setter_exceptions() {
    RegisterThreadedTest::construct(
        REGISTER_INTERCEPTOR_IC_SETTER_EXCEPTIONS.p(),
        Some(test_interceptor_ic_setter_exceptions),
        c"InterceptorICSetterExceptions".as_ptr(),
    );
}

pub static REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_interceptor_ic_setter_exceptions() {
    CcTest::construct(
        REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS.p(),
        Some(test_interceptor_ic_setter_exceptions),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"InterceptorICSetterExceptions".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERCEPTOR_IC_SETTER_EXCEPTIONS.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn test_null_named_interceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        CcTest::isolate(),
        c"x".as_ptr(),
        Local::<Data>::from_local_number(v8_num(42.0)),
        NONE,
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let value = compile_run_str(c"obj.x".as_ptr());
    check!(Value::is_int32(Local::<Value>::arrow(&raw const value)), c"value->IsInt32()");
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NULL_NAMED_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_null_named_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_NULL_NAMED_INTERCEPTOR.p(),
        Some(test_null_named_interceptor),
        c"NullNamedInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_NULL_NAMED_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_null_named_interceptor() {
    CcTest::construct(
        REGISTER_TEST_NULL_NAMED_INTERCEPTOR.p(),
        Some(test_null_named_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NullNamedInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NULL_NAMED_INTERCEPTOR.p());
}

/// Test that we ignore null interceptors.
pub unsafe fn test_null_indexed_interceptor() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const templ) as *mut Template,
        CcTest::isolate(),
        c"42".as_ptr(),
        Local::<Data>::from_local_number(v8_num(42.0)),
        NONE,
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let value = compile_run_str(c"obj[42]".as_ptr());
    check!(Value::is_int32(Local::<Value>::arrow(&raw const value)), c"value->IsInt32()");
    check_eq!(
        42,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const value),
            LocalContext::local(context)
        )),
        c"42 == value->Int32Value(context.local()).FromJust()"
    );
}

pub static REGISTER_NULL_INDEXED_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_null_indexed_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_NULL_INDEXED_INTERCEPTOR.p(),
        Some(test_null_indexed_interceptor),
        c"NullIndexedInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_NULL_INDEXED_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_null_indexed_interceptor() {
    CcTest::construct(
        REGISTER_TEST_NULL_INDEXED_INTERCEPTOR.p(),
        Some(test_null_indexed_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NullIndexedInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(interceptor_load_xic_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
            Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ))),
            LocalContext::local(env),
        ))),
    ));
    expect_true(c"obj.x === 42".as_ptr());
    expect_true(c"!obj.propertyIsEnumerable('x')".as_ptr());
}

pub static REGISTER_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_named_property_handler_getter_attributes() {
    RegisterThreadedTest::construct(
        REGISTER_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES.p(),
        Some(test_named_property_handler_getter_attributes),
        c"NamedPropertyHandlerGetterAttributes".as_ptr(),
    );
}

pub static REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_named_property_handler_getter_attributes() {
    CcTest::construct(
        REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES.p(),
        Some(test_named_property_handler_getter_attributes),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NamedPropertyHandlerGetterAttributes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NAMED_PROPERTY_HANDLER_GETTER_ATTRIBUTES.p());
}

pub unsafe fn test_regress256330() {
    if !(*V8_FLAGS.p()).turbofan.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::make(
        LocalContext::isolate(context),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"Bug".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    compile_run_str(c"\"use strict\"; var o = new Bug;function f(o) { o.x = 10; };%PrepareFunctionForOptimization(f);f(o); f(o); f(o);%OptimizeFunctionOnNextCall(f);f(o);".as_ptr());
    let status = v8_run_int32value(v8_compile_str(c"%GetOptimizationStatus(f)".as_ptr()));
    let mask = optimization_status::IS_FUNCTION | optimization_status::OPTIMIZED;
    check_eq!(mask, status & mask, c"mask == status & mask");
}

pub static REGISTER_REGRESS256330: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress256330() {
    RegisterThreadedTest::construct(REGISTER_REGRESS256330.p(), Some(test_regress256330), c"Regress256330".as_ptr());
}

pub static REGISTER_TEST_REGRESS256330: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress256330() {
    CcTest::construct(
        REGISTER_TEST_REGRESS256330.p(),
        Some(test_regress256330),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress256330".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS256330.p());
}

pub unsafe fn test_optimized_interceptor_setter() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Initialize fields to avoid transitions later.
    compile_run_str(c"var obj = new Obj;obj.age = 0;obj.accessor_age = 42;function setter(i) { this.accessor_age = i; };function getter() { return this.accessor_age; };function setAge(i) { obj.age = i; };Object.defineProperty(obj, 'age', { get:getter, set:setter });%PrepareFunctionForOptimization(setAge);setAge(1);setAge(2);setAge(3);%OptimizeFunctionOnNextCall(setAge);setAge(4);".as_ptr());
    // All stores went through the interceptor.
    expect_int32(c"obj.interceptor_age".as_ptr(), 4);
    expect_int32(c"obj.accessor_age".as_ptr(), 42);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_SETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_setter() {
    RegisterThreadedTest::construct(
        REGISTER_OPTIMIZED_INTERCEPTOR_SETTER.p(),
        Some(test_optimized_interceptor_setter),
        c"OptimizedInterceptorSetter".as_ptr(),
    );
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_setter() {
    CcTest::construct(
        REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER.p(),
        Some(test_optimized_interceptor_setter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorSetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_SETTER.p());
}

pub unsafe fn test_optimized_interceptor_getter() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    // Initialize fields to avoid transitions later.
    compile_run_str(c"var obj = new Obj;obj.age = 1;obj.accessor_age = 42;function getter() { return this.accessor_age; };function getAge() { return obj.interceptor_age; };Object.defineProperty(obj, 'interceptor_age', { get:getter });%PrepareFunctionForOptimization(getAge);getAge();getAge();getAge();%OptimizeFunctionOnNextCall(getAge);".as_ptr());
    // Access through interceptor.
    expect_int32(c"getAge()".as_ptr(), 1);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_GETTER: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_getter() {
    RegisterThreadedTest::construct(
        REGISTER_OPTIMIZED_INTERCEPTOR_GETTER.p(),
        Some(test_optimized_interceptor_getter),
        c"OptimizedInterceptorGetter".as_ptr(),
    );
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_getter() {
    CcTest::construct(
        REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER.p(),
        Some(test_optimized_interceptor_getter),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorGetter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_GETTER.p());
}

pub unsafe fn test_optimized_interceptor_field_read() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var obj = new Obj;obj.__proto__.interceptor_age = 42;obj.age = 100;function getAge() { return obj.interceptor_age; };%PrepareFunctionForOptimization(getAge);".as_ptr());
    expect_int32(c"getAge();".as_ptr(), 100);
    expect_int32(c"getAge();".as_ptr(), 100);
    expect_int32(c"getAge();".as_ptr(), 100);
    compile_run_str(c"%OptimizeFunctionOnNextCall(getAge);".as_ptr());
    // Access through interceptor.
    expect_int32(c"getAge();".as_ptr(), 100);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_READ: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_field_read() {
    RegisterThreadedTest::construct(
        REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_READ.p(),
        Some(test_optimized_interceptor_field_read),
        c"OptimizedInterceptorFieldRead".as_ptr(),
    );
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_field_read() {
    CcTest::construct(
        REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ.p(),
        Some(test_optimized_interceptor_field_read),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorFieldRead".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_READ.p());
}

pub unsafe fn test_optimized_interceptor_field_write() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let templ = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(templ, Some(interceptor_getter_plain), Some(interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Obj".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var obj = new Obj;obj.age = 100000;function setAge(i) { obj.age = i };%PrepareFunctionForOptimization(setAge);setAge(100);setAge(101);setAge(102);%OptimizeFunctionOnNextCall(setAge);setAge(103);".as_ptr());
    expect_int32(c"obj.age".as_ptr(), 100000);
    expect_int32(c"obj.interceptor_age".as_ptr(), 103);
}

pub static REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_WRITE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_optimized_interceptor_field_write() {
    RegisterThreadedTest::construct(
        REGISTER_OPTIMIZED_INTERCEPTOR_FIELD_WRITE.p(),
        Some(test_optimized_interceptor_field_write),
        c"OptimizedInterceptorFieldWrite".as_ptr(),
    );
}

pub static REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_optimized_interceptor_field_write() {
    CcTest::construct(
        REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE.p(),
        Some(test_optimized_interceptor_field_write),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"OptimizedInterceptorFieldWrite".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OPTIMIZED_INTERCEPTOR_FIELD_WRITE.p());
}

pub unsafe fn test_regress149912() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::make(
        LocalContext::isolate(context),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"Bug".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    compile_run_str(c"Number.prototype.__proto__ = new Bug; var x = 0; x.foo();".as_ptr());
}

pub static REGISTER_REGRESS149912: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress149912() {
    RegisterThreadedTest::construct(REGISTER_REGRESS149912.p(), Some(test_regress149912), c"Regress149912".as_ptr());
}

pub static REGISTER_TEST_REGRESS149912: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress149912() {
    CcTest::construct(
        REGISTER_TEST_REGRESS149912.p(),
        Some(test_regress149912),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress149912".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS149912.p());
}

pub unsafe fn test_regress625155() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let _scope = rt::scoped(HandleScope::new(LocalContext::isolate(context)));
    let templ = FunctionTemplate::make(
        LocalContext::isolate(context),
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
    add_interceptor(templ, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"Bug".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const templ),
                LocalContext::local(context),
            ),
        )),
    ));
    compile_run_str(
        c"Number.prototype.__proto__ = new Bug;var x;x = 0xDEAD;x.boom = 0;x = 's';x.boom = 0;x = 1.5;x.boom = 0;"
            .as_ptr(),
    );
}

pub static REGISTER_REGRESS625155: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress625155() {
    RegisterThreadedTest::construct(REGISTER_REGRESS625155.p(), Some(test_regress625155), c"Regress625155".as_ptr());
}

pub static REGISTER_TEST_REGRESS625155: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress625155() {
    CcTest::construct(
        REGISTER_TEST_REGRESS625155.p(),
        Some(test_regress625155),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress625155".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS625155.p());
}

pub unsafe fn test_regress125988() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    let intercept = FunctionTemplate::make(
        CcTest::isolate(),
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
    add_interceptor(intercept, Some(empty_interceptor_getter_plain), Some(empty_interceptor_setter_plain));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"Intercept".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(
                Local::<FunctionTemplate>::arrow(&raw const intercept),
                LocalContext::local(env),
            ),
        )),
    ));
    compile_run_str(c"var a = new Object();var b = new Intercept();var c = new Object();c.__proto__ = b;b.__proto__ = a;a.x = 23;for (var i = 0; i < 3; i++) c.x;".as_ptr());
    expect_boolean(c"c.hasOwnProperty('x')".as_ptr(), false);
    expect_int32(c"c.x".as_ptr(), 23);
    compile_run_str(c"a.y = 42;for (var i = 0; i < 3; i++) c.x;".as_ptr());
    expect_boolean(c"c.hasOwnProperty('x')".as_ptr(), false);
    expect_int32(c"c.x".as_ptr(), 23);
    expect_boolean(c"c.hasOwnProperty('y')".as_ptr(), false);
    expect_int32(c"c.y".as_ptr(), 42);
}

pub static REGISTER_REGRESS125988: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress125988() {
    RegisterThreadedTest::construct(REGISTER_REGRESS125988.p(), Some(test_regress125988), c"Regress125988".as_ptr());
}

pub static REGISTER_TEST_REGRESS125988: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress125988() {
    CcTest::construct(
        REGISTER_TEST_REGRESS125988.p(),
        Some(test_regress125988),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress125988".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS125988.p());
}

pub unsafe fn indexed_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1);
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&raw const result) as *mut Object,
        Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info)),
        0,
        Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 7)),
    ));
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn named_property_enumerator(info: *const PropertyCallbackInfo<Array>) {
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 2);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info));
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&raw const result) as *mut Object,
        context,
        0,
        Local::<Value>::from_local(v8_str(c"x".as_ptr())),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_u32(
        Local::<Array>::arrow(&raw const result) as *mut Object,
        context,
        1,
        Local::<Value>::from_local_symbol(Symbol::get_iterator(PropertyCallbackInfo::<Array>::get_isolate(info))),
    ));
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn test_get_own_property_names_with_interceptor() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 7)),
        NONE,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 42)),
        NONE,
    );
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(indexed_property_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(named_property_enumerator),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let global = Context::global(LocalContext::arrow(context));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"object".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = compile_run_str(c"Object.getOwnPropertyNames(object)".as_ptr());
    check!(Value::is_array(Local::<Value>::arrow(&raw const result)), c"result->IsArray()");
    let mut result_array = result.as_array();
    check_eq_2!(2, Array::length(Local::<Array>::arrow(&raw const result_array)), c"2u == result_array->Length()");
    check!(
        Value::is_string(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            0
        )))),
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    check!(
        Value::is_string(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            1
        )))),
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"7".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Array>::arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                0
            ))
        )),
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Array>::arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                1
            ))
        )),
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = compile_run_str(c"var ret = []; for (var k in object) ret.push(k); ret".as_ptr());
    check!(Value::is_array(Local::<Value>::arrow(&raw const result)), c"result->IsArray()");
    result_array = result.as_array();
    check_eq_2!(2, Array::length(Local::<Array>::arrow(&raw const result_array)), c"2u == result_array->Length()");
    check!(
        Value::is_string(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            0
        )))),
        c"result_array->Get(context.local(), 0).ToLocalChecked()->IsString()"
    );
    check!(
        Value::is_string(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
            Local::<Array>::arrow(&raw const result_array) as *mut Object,
            LocalContext::local(context),
            1
        )))),
        c"result_array->Get(context.local(), 1).ToLocalChecked()->IsString()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"7".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Array>::arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                0
            ))
        )),
        c"v8_str(\"7\") ->Equals(context.local(), result_array->Get(context.local(), 0).ToLocalChecked()) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<String>::arrow(&v8_str(c"x".as_ptr())) as *const Value,
            LocalContext::local(context),
            MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                Local::<Array>::arrow(&raw const result_array) as *mut Object,
                LocalContext::local(context),
                1
            ))
        )),
        c"v8_str(\"x\") ->Equals(context.local(), result_array->Get(context.local(), 1).ToLocalChecked()) .FromJust()"
    );
    result = compile_run_str(c"Object.getOwnPropertySymbols(object)".as_ptr());
    check!(Value::is_array(Local::<Value>::arrow(&raw const result)), c"result->IsArray()");
    result_array = result.as_array();
    check_eq_2!(1, Array::length(Local::<Array>::arrow(&raw const result_array)), c"1u == result_array->Length()");
    check!(Maybe::<bool>::from_just_mut(&mut Value::equals(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(Local::<Array>::arrow(&raw const result_array) as *mut Object, LocalContext::local(context), 0))), LocalContext::local(context), Local::<Value>::from_local_symbol(Symbol::get_iterator(isolate)))), c"result_array->Get(context.local(), 0) .ToLocalChecked() ->Equals(context.local(), v8::Symbol::GetIterator(isolate)) .FromJust()");
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR.p(),
        Some(test_get_own_property_names_with_interceptor),
        c"GetOwnPropertyNamesWithInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_interceptor() {
    CcTest::construct(
        REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR.p(),
        Some(test_get_own_property_names_with_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INTERCEPTOR.p());
}

pub unsafe fn indexed_property_enumerator_exception(info: *const PropertyCallbackInfo<Array>) {
    Isolate::throw_exception(
        PropertyCallbackInfo::<Array>::get_isolate(info),
        Local::<Value>::from_local_number(v8_num(42.0)),
    );
}

pub unsafe fn test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 7)),
        NONE,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 42)),
        NONE,
    );
    // First just try a failing indexed interceptor.
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(indexed_property_enumerator_exception),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let global = Context::global(LocalContext::arrow(context));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"object".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = compile_run_str(
        c"var result  = []; try {   for (var k in object) result .push(k);} catch (e) {  result  = e}result ".as_ptr(),
    );
    check!(!Value::is_array(Local::<Value>::arrow(&raw const result)), c"!result->IsArray()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(42.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
    result = compile_run_str(
        c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".as_ptr(),
    );
    check!(!Value::is_array(Local::<Value>::arrow(&raw const result)), c"!result->IsArray()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(42.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(42)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<
    RegisterThreadedTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    RegisterThreadedTest::construct(
        REGISTER_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p(),
        Some(test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".as_ptr(),
    );
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026() {
    CcTest::construct(
        REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p(),
        Some(test_get_own_property_names_with_indexed_interceptor_exceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithIndexedInterceptorExceptions_regress4026".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_INDEXED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p());
}

pub unsafe fn named_property_enumerator_exception(info: *const PropertyCallbackInfo<Array>) {
    Isolate::throw_exception(
        PropertyCallbackInfo::<Array>::get_isolate(info),
        Local::<Value>::from_local_number(v8_num(43.0)),
    );
}

pub unsafe fn test_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let obj_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"7".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 7)),
        NONE,
    );
    Template::set_isolate(
        Local::<ObjectTemplate>::arrow(&raw const obj_template) as *mut Template,
        isolate,
        c"x".as_ptr(),
        Local::<Data>::from_local_integer(Integer::make(isolate, 42)),
        NONE,
    );
    // First just try a failing indexed interceptor.
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            None,
            None,
            Some(named_property_enumerator_exception),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let global = Context::global(LocalContext::arrow(context));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"object".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj_template),
            LocalContext::local(context),
        ))),
    ));
    let mut result = compile_run_str(
        c"var result = []; try {   for (var k in object) result.push(k);} catch (e) {  result = e}result".as_ptr(),
    );
    check!(!Value::is_array(Local::<Value>::arrow(&raw const result)), c"!result->IsArray()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(43.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
    result = compile_run_str(
        c"var result = [];try {   result = Object.keys(object);} catch (e) {  result = e;}result".as_ptr(),
    );
    check!(!Value::is_array(Local::<Value>::arrow(&raw const result)), c"!result->IsArray()");
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<Number>::arrow(&v8_num(43.0)) as *const Value,
            LocalContext::local(context),
            result
        )),
        c"v8_num(43)->Equals(context.local(), result).FromJust()"
    );
}

pub static REGISTER_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<
    RegisterThreadedTest,
> = rt::Global::zeroed();

pub unsafe fn start_register_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    RegisterThreadedTest::construct(
        REGISTER_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p(),
        Some(test_get_own_property_names_with_named_interceptor_exceptions_regress4026),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".as_ptr(),
    );
}

pub static REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_get_own_property_names_with_named_interceptor_exceptions_regress4026() {
    CcTest::construct(
        REGISTER_TEST_GET_OWN_PROPERTY_NAMES_WITH_NAMED_INTERCEPTOR_EXCEPTIONS_REGRESS4026.p(),
        Some(test_get_own_property_names_with_named_interceptor_exceptions_regress4026),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"GetOwnPropertyNamesWithNamedInterceptorExceptions_regress4026".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    pub unsafe fn set_query_should_throw(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn getter_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_getter_should_throw(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn descriptor_should_throw(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_descriptor_should_throw(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 2, 1, value as u8)
    }
}

impl PreprocessExceptionTestConfig {
    #[inline]
    pub unsafe fn new() -> Self { Self { bits: 0 } }
}

pub unsafe fn get_pet_config<T: Copy, const N: u32>(
    info: *const PropertyCallbackInfo<T>,
) -> *mut PreprocessExceptionTestConfig
where
    PropertyCallbackInfo<T>: GetIsolate,
{
    get_data::<PropertyCallbackInfo<T>, PreprocessExceptionTestConfig, N>(info)
}

pub unsafe fn to_string(kind: ExceptionContext) -> *const i8 {
    match kind {
        ExceptionContext::Unknown => c"Unknown".as_ptr(),
        ExceptionContext::Constructor => c"Constructor".as_ptr(),
        ExceptionContext::Operation => c"Operation".as_ptr(),
        ExceptionContext::AttributeGet => c"AttributeGet".as_ptr(),
        ExceptionContext::AttributeSet => c"AttributeSet".as_ptr(),
        ExceptionContext::IndexedQuery => c"IndexedQuery".as_ptr(),
        ExceptionContext::IndexedGetter => c"IndexedGetter".as_ptr(),
        ExceptionContext::IndexedDescriptor => c"IndexedDescriptor".as_ptr(),
        ExceptionContext::IndexedSetter => c"IndexedSetter".as_ptr(),
        ExceptionContext::IndexedDefiner => c"IndexedDefiner".as_ptr(),
        ExceptionContext::IndexedDeleter => c"IndexedDeleter".as_ptr(),
        ExceptionContext::NamedQuery => c"NamedQuery".as_ptr(),
        ExceptionContext::NamedGetter => c"NamedGetter".as_ptr(),
        ExceptionContext::NamedDescriptor => c"NamedDescriptor".as_ptr(),
        ExceptionContext::NamedSetter => c"NamedSetter".as_ptr(),
        ExceptionContext::NamedDefiner => c"NamedDefiner".as_ptr(),
        ExceptionContext::NamedDeleter => c"NamedDeleter".as_ptr(),
        ExceptionContext::NamedEnumerator => c"NamedEnumerator".as_ptr(),
    }
}

pub unsafe fn preprocess_exception_test_callback(info: ExceptionPropagationMessage) {
    let isolate = ExceptionPropagationMessage::get_isolate(&raw const info);
    let exception = ExceptionPropagationMessage::get_exception(&raw const info);
    let context = Isolate::get_current_context(isolate);
    let message_key = v8_str(c"message".as_ptr());
    let message_value = MaybeLocal::<String>::to_local_checked(&mut Value::to_string(
        Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const exception),
            context,
            Local::<Value>::from_local(message_key),
        ))),
        context,
    ));
    rt::object!(
        interface_name = Utf8Value::construct(
            isolate,
            Local::<Value>::from_local(ExceptionPropagationMessage::get_interface_name(&raw const info))
        )
    );
    rt::object!(
        property_name = Utf8Value::construct(
            isolate,
            Local::<Value>::from_local(ExceptionPropagationMessage::get_property_name(&raw const info))
        )
    );
    rt::object!(message = Utf8Value::construct(isolate, Local::<Value>::from_local(message_value)));
    rt::local!(buf, array<i8, 256>);
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 256>, 256>(buf),
        c"%s:%s:%s: %s".as_ptr(),
        rt::va!(
            Utf8Value::deref(interface_name),
            Utf8Value::deref(property_name),
            to_string(ExceptionPropagationMessage::get_exception_context(&raw const info)),
            Utf8Value::deref(message)
        ),
    );
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::create_data_property(
            Local::<Object>::arrow(&raw const exception),
            context,
            Local::<Name>::from_local(message_key),
            Local::<Value>::from_local(v8_str(array::<i8, 256>::data(buf))),
        ),
    );
}

pub unsafe fn check_message(try_catch: *mut TryCatch, expected_message: *const i8) {
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    let message_key = v8_str(c"message".as_ptr());
    let isolate = Isolate::get_current();
    let context = Isolate::get_current_context(isolate);
    let result = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&TryCatch::exception(try_catch).as_()),
        context,
        Local::<Value>::from_local(message_key),
    ));
    check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
    rt::object!(message = Utf8Value::construct(isolate, Local::<Value>::from_local(result.as_string())));
    // Compare as std::string in order to see a readable message on failure.
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(message), rt::zeroed!(allocator<i8>));
        cmp_eq_impl_string_2(t.live(), {
            <basic_string<i8>>::construct_with_s(t_2.p(), expected_message, rt::zeroed!(allocator<i8>));
            t_2.live()
        })
    };
    rt::check!(_cmp, v8_fatal, c"std::string(*message) == std::string(expected_message)");
    TryCatch::reset(try_catch);
}

// Named interceptor callbacks.

pub unsafe fn pet_named_query(name: Local<Name>, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if (*get_pet_config::<Integer, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info)).query_should_throw()
    {
        Isolate::throw_error::<20, 20>(
            PropertyCallbackInfo::<Integer>::get_isolate(info),
            rt::literal(b"Named query failed.\0"),
        );
    } else {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
    }
    Intercepted::Yes
}

pub unsafe fn pet_named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pet_named_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn pet_named_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*get_pet_config::<Value, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)).getter_should_throw() {
        Isolate::throw_error::<21, 21>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Named getter failed.\0"),
        );
    } else {
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 153);
    }
    Intercepted::Yes
}

pub unsafe fn pet_named_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_named_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn pet_named_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::throw_error::<21, 21>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Named setter failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_named_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_named_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn pet_named_deleter(name: Local<Name>, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    Isolate::throw_error::<22, 22>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Named deleter failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_named_deleter_plain(p0: usize, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_named_deleter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn pet_named_definer(
    name: Local<Name>,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::throw_error::<22, 22>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Named definer failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_named_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    pet_named_definer(rt::same_bytes(p0), p1, p2) as u32
}

pub unsafe fn pet_named_descriptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_named_descriptor(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn pet_named_descriptor(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*get_pet_config::<Value, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info))
        .descriptor_should_throw()
    {
        Isolate::throw_error::<25, 25>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Named descriptor failed.\0"),
        );
    } else {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let descriptor = Object::make(isolate);
        let ctx = Isolate::get_current_context(isolate);
        let true_value = Boolean::make(isolate, true);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"value".as_ptr())),
                Local::<Value>::from_local_name(property),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"writable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"enumerable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"configurable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        ReturnValue::<Value>::set_local::<Object>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            descriptor,
        );
    }
    Intercepted::Yes
}

// Indexed interceptor callbacks.

pub unsafe fn pet_indexed_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    if (*get_pet_config::<Integer, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info)).query_should_throw()
    {
        Isolate::throw_error::<22, 22>(
            PropertyCallbackInfo::<Integer>::get_isolate(info),
            rt::literal(b"Indexed query failed.\0"),
        );
    } else {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    pet_indexed_query(p0, p1) as u32
}

pub unsafe fn pet_indexed_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*get_pet_config::<Value, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)).getter_should_throw() {
        Isolate::throw_error::<23, 23>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Indexed getter failed.\0"),
        );
    } else {
        ReturnValue::<Value>::set_i32(&mut PropertyCallbackInfo::<Value>::get_return_value(info), 153);
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_indexed_getter(p0, p1) as u32
}

pub unsafe fn pet_indexed_setter(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::throw_error::<23, 23>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Indexed setter failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_indexed_setter_plain(p0: u32, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_indexed_setter(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn pet_indexed_deleter(index: u32, info: *const PropertyCallbackInfo<Boolean>) -> Intercepted {
    Isolate::throw_error::<24, 24>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Indexed deleter failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_indexed_deleter_plain(p0: u32, p1: *const PropertyCallbackInfo<Boolean>) -> u32 {
    pet_indexed_deleter(p0, p1) as u32
}

pub unsafe fn pet_indexed_definer(
    index: u32,
    desc: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    Isolate::throw_error::<24, 24>(
        PropertyCallbackInfo::<Boolean>::get_isolate(info),
        rt::literal(b"Indexed definer failed.\0"),
    );
    Intercepted::Yes
}

pub unsafe fn pet_indexed_definer_plain(
    p0: u32,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    pet_indexed_definer(p0, p1, p2) as u32
}

pub unsafe fn pet_indexed_descriptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    if (*get_pet_config::<Value, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info))
        .descriptor_should_throw()
    {
        Isolate::throw_error::<27, 27>(
            PropertyCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Indexed descriptor failed.\0"),
        );
    } else {
        let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
        let descriptor = Object::make(isolate);
        let ctx = Isolate::get_current_context(isolate);
        let true_value = Boolean::make(isolate, true);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"value".as_ptr())),
                Local::<Value>::from_local_integer(v8_uint(index)),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"writable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"enumerable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::set(
                Local::<Object>::arrow(&raw const descriptor),
                ctx,
                Local::<Value>::from_local(v8_str(c"configurable".as_ptr())),
                Local::<Value>::from_local_boolean(true_value),
            ),
        );
        ReturnValue::<Value>::set_local::<Object>(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            descriptor,
        );
    }
    Intercepted::Yes
}

pub unsafe fn pet_indexed_descriptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    pet_indexed_descriptor(p0, p1) as u32
}

pub unsafe fn test_preprocess_exception_from_interceptors(
    isolate: *mut Isolate,
    config: *mut PreprocessExceptionTestConfig,
    ctx: Local<Context>,
    obj: Local<Object>,
    is_descriptor_callback_available: bool,
) {
    rt::object!(try_catch = TryCatch::construct(isolate));
    (*config).set_query_should_throw(true);
    (*config).set_getter_should_throw(true);
    (*config).set_descriptor_should_throw(true);
    //
    // Check query callbacks.
    //
    let mut expected: *const i8 = c"MyClass:foo:NamedQuery: Named query failed.".as_ptr();
    __ignore_type::assign::<Maybe<u32>>(
        IGNORE_STATIC.p(),
        &Object::get_property_attributes(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::has_own_property(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"Object.hasOwn(obj, 'foo');".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedQuery: Indexed query failed.".as_ptr();
    __ignore_type::assign::<Maybe<u32>>(
        IGNORE_STATIC.p(),
        &Object::get_property_attributes(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(1)),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::has_own_property(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"1".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"Object.hasOwn(obj, 1);".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedQuery: Indexed query failed.".as_ptr();
    __ignore_type::assign::<Maybe<u32>>(
        IGNORE_STATIC.p(),
        &Object::get_property_attributes(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xfffffffe)),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::has_own_property(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"4294967294".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.hasOwn(obj, 0xfffffffe);".as_ptr()),
    );
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedQuery: Named query failed.".as_ptr();
    __ignore_type::assign::<Maybe<u32>>(
        IGNORE_STATIC.p(),
        &Object::get_property_attributes(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xffffffff)),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::has_own_property(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"4294967295".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.hasOwn(obj, 0xffffffff);".as_ptr()),
    );
    check_message(try_catch, expected);
    //
    // Check getter callbacks.
    //
    expected = c"MyClass:foo:NamedGetter: Named getter failed.".as_ptr();
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get(Local::<Object>::arrow(&raw const obj), ctx, Local::<Value>::from_local(v8_str(c"foo".as_ptr()))),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj.foo".as_ptr()));
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj['foo']".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedGetter: Indexed getter failed.".as_ptr();
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get(Local::<Object>::arrow(&raw const obj), ctx, Local::<Value>::from_local_integer(v8_uint(1))),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[1]".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedGetter: Indexed getter failed.".as_ptr();
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xfffffffe)),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[0xfffffffe]".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedGetter: Named getter failed.".as_ptr();
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xffffffff)),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[0xffffffff]".as_ptr()));
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[4294967295]".as_ptr()));
    check_message(try_catch, expected);
    //
    // Check setter callbacks.
    //
    let value = Local::<Value>::from_local(v8_str(c"value".as_ptr()));
    expected = c"MyClass:foo:NamedSetter: Named setter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::set(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
            value,
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj.foo = 42;".as_ptr()));
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj['foo'] = 42;".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedSetter: Indexed setter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::set(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(1)),
            value,
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[1] = 42;".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedSetter: Indexed setter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::set(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xfffffffe)),
            value,
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[0xfffffffe] = 42;".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedSetter: Named setter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::set(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local_integer(v8_uint(0xffffffff)),
            value,
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"obj[0xffffffff] = 42;".as_ptr()));
    check_message(try_catch, expected);
    //
    // Check deleter callbacks.
    //
    expected = c"MyClass:foo:NamedDeleter: Named deleter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::delete(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"delete obj.foo;".as_ptr()));
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"delete obj['foo'];".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:1:IndexedDeleter: Indexed deleter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::delete(Local::<Object>::arrow(&raw const obj), ctx, Local::<Value>::from_local(v8_str(c"1".as_ptr()))),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"delete obj[1];".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967294:IndexedDeleter: Indexed deleter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::delete(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local(v8_str(c"4294967294".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"delete obj[0xfffffffe];".as_ptr()));
    check_message(try_catch, expected);
    expected = c"MyClass:4294967295:NamedDeleter: Named deleter failed.".as_ptr();
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::delete(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Value>::from_local(v8_str(c"4294967295".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(IGNORE_STATIC.p(), &compile_run_str(c"delete obj[0xffffffff];".as_ptr()));
    check_message(try_catch, expected);
    //
    // Check descriptor callbacks.
    //
    expected = if is_descriptor_callback_available {
        c"MyClass:foo:NamedDescriptor: Named descriptor failed.".as_ptr()
    } else {
        c"MyClass:foo:NamedQuery: Named query failed.".as_ptr()
    };
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get_own_property_descriptor(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 'foo');".as_ptr()),
    );
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:1:IndexedDescriptor: Indexed descriptor failed.".as_ptr()
    } else {
        c"MyClass:1:IndexedQuery: Indexed query failed.".as_ptr()
    };
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get_own_property_descriptor(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"1".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 1);".as_ptr()),
    );
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967294:IndexedDescriptor: Indexed descriptor failed.".as_ptr()
    } else {
        c"MyClass:4294967294:IndexedQuery: Indexed query failed.".as_ptr()
    };
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get_own_property_descriptor(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"4294967294".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 0xfffffffe);".as_ptr()),
    );
    check_message(try_catch, expected);
    expected = if is_descriptor_callback_available {
        c"MyClass:4294967295:NamedDescriptor: Named descriptor failed.".as_ptr()
    } else {
        c"MyClass:4294967295:NamedQuery: Named query failed.".as_ptr()
    };
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get_own_property_descriptor(
            Local::<Object>::arrow(&raw const obj),
            ctx,
            Local::<Name>::from_local(v8_str(c"4294967295".as_ptr())),
        ),
    );
    check_message(try_catch, expected);
    __ignore_type::assign::<Local<Value>>(
        IGNORE_STATIC.p(),
        &compile_run_str(c"Object.getOwnPropertyDescriptor(obj, 0xffffffff);".as_ptr()),
    );
    check_message(try_catch, expected);
    //
    // Check definer callbacks.
    //
    (*config).set_query_should_throw(false);
    (*config).set_getter_should_throw(false);
    (*config).set_descriptor_should_throw(false);
    {
        let value = Local::<Value>::from_local(v8_str(c"value".as_ptr()));
        rt::object!(descriptor = PropertyDescriptor::construct_with_value(value));
        expected = c"MyClass:foo:NamedDefiner: Named definer failed.".as_ptr();
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_own_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
                value,
                NONE,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
                descriptor,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Local<Value>>(
            IGNORE_STATIC.p(),
            &compile_run_str(c"Object.defineProperty(obj, 'foo', {});".as_ptr()),
        );
        check_message(try_catch, expected);
        expected = c"MyClass:1:IndexedDefiner: Indexed definer failed.".as_ptr();
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_own_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"1".as_ptr())),
                value,
                NONE,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"1".as_ptr())),
                descriptor,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Local<Value>>(
            IGNORE_STATIC.p(),
            &compile_run_str(c"Object.defineProperty(obj, 1, {});".as_ptr()),
        );
        check_message(try_catch, expected);
        expected = c"MyClass:4294967294:IndexedDefiner: Indexed definer failed.".as_ptr();
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_own_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"4294967294".as_ptr())),
                value,
                NONE,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"4294967294".as_ptr())),
                descriptor,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Local<Value>>(
            IGNORE_STATIC.p(),
            &compile_run_str(c"Object.defineProperty(obj, 0xfffffffe, {});".as_ptr()),
        );
        check_message(try_catch, expected);
        expected = c"MyClass:4294967295:NamedDefiner: Named definer failed.".as_ptr();
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_own_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"4294967295".as_ptr())),
                value,
                NONE,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::define_property(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Name>::from_local(v8_str(c"4294967295".as_ptr())),
                descriptor,
            ),
        );
        check_message(try_catch, expected);
        __ignore_type::assign::<Local<Value>>(
            IGNORE_STATIC.p(),
            &compile_run_str(c"Object.defineProperty(obj, 0xffffffff, {});".as_ptr()),
        );
        check_message(try_catch, expected);
    }
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn test_preprocess_exception_from_interceptors_without_descriptor_callback() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks, true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::make(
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
    FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let obj_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const ctor));
    Isolate::set_exception_propagation_callback(isolate, Some(preprocess_exception_test_callback));
    let mut config = PreprocessExceptionTestConfig::new();
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_named_getter_plain),
            Some(pet_named_setter_plain),
            Some(pet_named_query_plain),
            Some(pet_named_deleter_plain),
            /* enumerator */ None,
            Some(pet_named_definer_plain),
            /* descriptor */ None,
            Local::<Data>::from_local_external(make_data(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_indexed_getter_plain),
            Some(pet_indexed_setter_plain),
            Some(pet_indexed_query_plain),
            Some(pet_indexed_deleter_plain),
            /* enumerator */ None,
            Some(pet_indexed_definer_plain),
            /* descriptor */ None,
            Local::<Data>::from_local_external(make_data(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let ctx = LocalContext::local(env);
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        ctx,
    ));
    let global = Context::global(Local::<Context>::arrow(&raw const ctx));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let is_descriptor_callback_available = false;
    test_preprocess_exception_from_interceptors(isolate, &raw mut config, ctx, obj, is_descriptor_callback_available);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_from_interceptors_without_descriptor_callback() {
    CcTest::construct(
        REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK.p(),
        Some(test_preprocess_exception_from_interceptors_without_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionFromInterceptorsWithoutDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITHOUT_DESCRIPTOR_CALLBACK.p());
}

/// Can't use THREADED_TEST because this test requires setting an exception
/// preprocessing callback which might be observable in other tests.
pub unsafe fn test_preprocess_exception_from_interceptors_with_descriptor_callback() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks, true);
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctor = FunctionTemplate::make(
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
    FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let obj_template = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const ctor));
    Isolate::set_exception_propagation_callback(isolate, Some(preprocess_exception_test_callback));
    let mut config = PreprocessExceptionTestConfig::new();
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &NamedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_named_getter_plain),
            Some(pet_named_setter_plain),
            Some(pet_named_query_plain),
            Some(pet_named_deleter_plain),
            /* enumerator */ None,
            Some(pet_named_definer_plain),
            Some(pet_named_descriptor_plain),
            Local::<Data>::from_local_external(make_data(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        &IndexedPropertyHandlerConfiguration::with_definer_and_descriptor(
            Some(pet_indexed_getter_plain),
            Some(pet_indexed_setter_plain),
            Some(pet_indexed_query_plain),
            Some(pet_indexed_deleter_plain),
            /* enumerator */ None,
            Some(pet_indexed_definer_plain),
            Some(pet_indexed_descriptor_plain),
            Local::<Data>::from_local_external(make_data(isolate, &raw mut config as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let ctx = LocalContext::local(env);
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj_template),
        ctx,
    ));
    let global = Context::global(Local::<Context>::arrow(&raw const ctx));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    let is_descriptor_callback_available = true;
    test_preprocess_exception_from_interceptors(isolate, &raw mut config, ctx, obj, is_descriptor_callback_available);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_from_interceptors_with_descriptor_callback() {
    CcTest::construct(
        REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK.p(),
        Some(test_preprocess_exception_from_interceptors_with_descriptor_callback),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionFromInterceptorsWithDescriptorCallback".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_FROM_INTERCEPTORS_WITH_DESCRIPTOR_CALLBACK.p());
}

pub unsafe fn invoke_arg_and_maybe_throw_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    if FunctionCallbackInfo::<Value>::length(info) > 0
        && Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
    {
        let context = Isolate::get_current_context(isolate);
        __ignore_type::assign::<MaybeLocal<Value>>(
            IGNORE_STATIC.p(),
            &Function::call(
                Local::<Function>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0).as_function()),
                context,
                Local::<Value>::from_local_object(Context::global(Local::<Context>::arrow(&raw const context))),
                0,
                std::ptr::null_mut::<Local<Value>>(),
            ),
        );
    }
    if FunctionCallbackInfo::<Value>::length(info) > 1
        && Value::is_true(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
    {
        Isolate::throw_error::<23, 23>(isolate, rt::literal(b"Direct callback error.\0"));
    }
}

pub unsafe fn unwind_inner_stack_then_throw_getter(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let ctx = Isolate::get_current_context(isolate);
    MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(
        ctx,
        c"try { globalThis.stress_throw(); } catch {}".as_ptr(),
    ));
    Isolate::throw_error::<21, 21>(isolate, rt::literal(b"After nested unwind.\0"));
    Intercepted::Yes
}

pub unsafe fn unwind_inner_stack_then_throw_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    unwind_inner_stack_then_throw_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn secondary_stack_fast_api_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
    secondary_stack_fast_api_callback(rt::same_bytes(p0), p1, *p2)
}

pub unsafe fn secondary_stack_fast_api_callback(receiver: Local<Object>, mode: i32, options: FastApiCallbackOptions) {
    let isolate = options.isolate;
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    if mode == 1 || mode == 3 {
        let ctx = Isolate::get_current_context(isolate);
        let holder_name: *const i8 =
            if mode == 1 { c"interceptor_obj".as_ptr() } else { c"unwind_interceptor_obj".as_ptr() };
        let obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const ctx))),
            ctx,
            Local::<Value>::from_local(v8_str(holder_name)),
        ))
        .as_();
        __ignore_type::assign::<MaybeLocal<Value>>(
            IGNORE_STATIC.p(),
            &Object::get(
                Local::<Object>::arrow(&raw const obj),
                ctx,
                Local::<Value>::from_local(v8_str(c"prop".as_ptr())),
            ),
        );
    } else if mode == 2 {
        Isolate::throw_error::<16, 16>(isolate, rt::literal(b"Fast API error.\0"));
    }
}

pub unsafe fn secondary_stack_slow_api_callback(info: *const FunctionCallbackInfo<Value>) {
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ctx = Isolate::get_current_context(isolate);
    let mode = Maybe::<i32>::from_just_mut(&mut Value::int32_value(
        Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
        ctx,
    ));
    check!(mode == 1 || mode == 3, c"mode == 1 || mode == 3");
    let holder_name: *const i8 =
        if mode == 1 { c"interceptor_obj".as_ptr() } else { c"unwind_interceptor_obj".as_ptr() };
    let obj = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const ctx))),
        ctx,
        Local::<Value>::from_local(v8_str(holder_name)),
    ))
    .as_();
    __ignore_type::assign::<MaybeLocal<Value>>(
        IGNORE_STATIC.p(),
        &Object::get(Local::<Object>::arrow(&raw const obj), ctx, Local::<Value>::from_local(v8_str(c"prop".as_ptr()))),
    );
}

pub unsafe fn run_preprocess_exception_on_wasm_secondary_stack_test(
    isolate: *mut Isolate,
    reserved_pages: *mut rt::c_void,
    reserve_size: usize,
) {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    Isolate::set_exception_propagation_callback(isolate, Some(preprocess_exception_test_callback));
    let ctor = FunctionTemplate::make(
        isolate,
        Some(invoke_arg_and_maybe_throw_callback),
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
    FunctionTemplate::set_class_name(Local::<FunctionTemplate>::arrow(&raw const ctor), v8_str(c"MyClass".as_ptr()));
    let mut pet_config = PreprocessExceptionTestConfig::new();
    pet_config.set_getter_should_throw(true);
    let interceptor_ctor = FunctionTemplate::make(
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
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const interceptor_ctor),
        v8_str(c"InterceptorHolder".as_ptr()),
    );
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const interceptor_ctor,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(pet_named_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::from_local_external(make_data(isolate, &raw mut pet_config as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    let unwind_interceptor_ctor = FunctionTemplate::make(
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
    FunctionTemplate::set_class_name(
        Local::<FunctionTemplate>::arrow(&raw const unwind_interceptor_ctor),
        v8_str(c"UnwindHolder".as_ptr()),
    );
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const unwind_interceptor_ctor,
        ))),
        &NamedPropertyHandlerConfiguration::new(
            Some(unwind_inner_stack_then_throw_getter_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    let c_func = CFunction::make::<
        unsafe fn(usize, i32, *mut FastApiCallbackOptions),
        CFunctionBuilderWithFunctionObjectI32Void,
    >(Some(secondary_stack_fast_api_callback_plain), Int64Representation::Number);
    let fast_api_tpl = FunctionTemplate::make(
        isolate,
        Some(secondary_stack_slow_api_callback),
        Local::<Data>::from_local_value(Local::<Value>::new()),
        Local::<Signature>::new(),
        1,
        ConstructorBehavior::Throw,
        SideEffectType::HasSideEffect,
        &raw const c_func,
        0,
        0,
        0,
    );
    let ctx = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::new(),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(ctx));
    let global = Context::global(Local::<Context>::arrow(&raw const ctx));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"MyClass".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const ctor), ctx),
        )),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"interceptor_obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const interceptor_ctor,
            ))),
            ctx,
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"unwind_interceptor_obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const unwind_interceptor_ctor,
            ))),
            ctx,
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const global),
        ctx,
        Local::<Value>::from_local(v8_str(c"fast_api".as_ptr())),
        Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(
            &mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const fast_api_tpl), ctx),
        )),
    ));
    // 0: (externref) -> ()
    // 1: (externref, i32) -> i32
    // 2: (i32) -> ()
    // 3: (externref, externref) -> i32
    // 4: (i32) -> externref
    // probe(exn, s): charCodeAt(s, 0) + (try_table { throw exn },
    // charCodeAt(s, 0))
    // call_fast(mode): try_table (catch tag 0) { fast_api(mode) }
    MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"const vec = (...b) => [b.length, ...b];const str = s => vec(...Array.from(s, c => c.charCodeAt(0)));const bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(5,    0x60, 1, 0x6f, 0,    0x60, 2, 0x6f, 0x7f, 1, 0x7f,    0x60, 1, 0x7f, 0,    0x60, 2, 0x6f, 0x6f, 1, 0x7f,    0x60, 1, 0x7f, 1, 0x6f),  2, ...vec(3,    ...str('m'), ...str('tag'), 4, 0, 0,    ...str('wasm:js-string'), ...str('charCodeAt'), 0, 1,    ...str('m'), ...str('fast_api'), 0, 2),  3, ...vec(2, 3, 4),  7, ...vec(2,    ...str('probe'), 0, 2,    ...str('call_fast'), 0, 3),  10, ...vec(2,    ...vec(0,      0x20, 1, 0x41, 0, 0x10, 0,      0x02, 0x40, 0x1f, 0x40, 1, 0x02, 0,        0x20, 0, 0x08, 0,      0x0b, 0x0b,      0x20, 1, 0x41, 0, 0x10, 0,      0x6a, 0x0b),    ...vec(0,      0x02, 0x6f, 0x1f, 0x40, 1, 0x00, 0, 0,        0x20, 0, 0x10, 1,      0x0b, 0xd0, 0x6f, 0x0b, 0x0b))]);const mod = new WebAssembly.Module(bytes, {builtins: ['js-string']});const inst = new WebAssembly.Instance(mod, {  m: {tag: WebAssembly.JSTag, fast_api: globalThis.fast_api}});globalThis.probe_raw = inst.exports.probe;globalThis.promising_probe = WebAssembly.promising(inst.exports.probe);globalThis.promising_call_fast =    WebAssembly.promising(inst.exports.call_fast);".as_ptr()));
    if !(*V8_FLAGS.p()).liftoff_only.to_bool() && !(*V8_FLAGS.p()).disable_optimizing_compilers.to_bool() {
        MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(
            ctx,
            c"%WasmTierUpFunction(globalThis.probe_raw);".as_ptr(),
        ));
    }
    if !reserved_pages.is_null() {
        let object = get_platform_page_allocator();
        rt::check!(
            ((**(object as *const *const PageAllocatorVtable)).free_pages)(object, reserved_pages, reserve_size),
            v8_fatal,
            c"i::GetPlatformPageAllocator()->FreePages(reserved_pages, reserve_size)"
        );
    }
    // 1. Wasm `throw` caught locally on a JSPI secondary stack inside an API
    // callback must NOT trigger ExceptionPropagationCallback (nor run JS getters
    // that transition `s` into a ThinString mid-function).
    MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.getter_ran = false;const key = {['A'.repeat(32)]: 1};const s = String.fromCharCode(...new Array(32).fill(65));%SimulateNewspaceFull();const exn = {  get message() {    ({})[s];    globalThis.getter_ran = true;    return 'wasm error';  }};globalThis.probe_result = -1;new MyClass(() => {  promising_probe(exn, s).then(v => {    globalThis.probe_result = v;  });}, false);".as_ptr()));
    Isolate::perform_microtask_checkpoint(isolate);
    check!(
        Value::boolean_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(
                ctx,
                c"!globalThis.getter_ran".as_ptr()
            ))),
            isolate
        ),
        c"CompileRun(ctx, \"!globalThis.getter_ran\") .ToLocalChecked() ->BooleanValue(isolate)"
    );
    check_eq!(
        130,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(
                ctx,
                c"globalThis.probe_result".as_ptr()
            ))),
            ctx
        )),
        c"130 == CompileRun(ctx, \"globalThis.probe_result\") .ToLocalChecked() ->Int32Value(ctx) .FromJust()"
    );
    // 2. An exception thrown directly by the API callback on the central stack
    // after the JSPI call returns must still be preprocessed.
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        __ignore_type::assign::<MaybeLocal<Value>>(
            IGNORE_STATIC.p(),
            &compile_run_context(
                ctx,
                c"new MyClass(() => promising_probe({message: 'inner'}, 'B'.repeat(32)),            true);".as_ptr(),
            ),
        );
        check_message(try_catch, c":MyClass:Constructor: Direct callback error.".as_ptr());
    }
    // 3. An API interceptor invoked from C++ while the topmost V8 frame is on a
    // JSPI secondary stack must still have its direct exception preprocessed.
    MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(1).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
    Isolate::perform_microtask_checkpoint(isolate);
    {
        let msg =
            MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.caught_msg".as_ptr()));
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"InterceptorHolder:prop:NamedGetter: Named getter failed.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            })
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"std::string(*utf8) == std::string( \"InterceptorHolder:prop:NamedGetter: Named getter failed.\")"
        );
    }
    // 4. A direct ThrowError inside a Wasm Fast API call (WASM_TO_JS frame on the
    // JSPI secondary stack) must not crash or be misattributed to an outer API
    // callback.
    if (*V8_FLAGS.p()).turbo_fast_api_calls.to_bool() {
        MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(2).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
        Isolate::perform_microtask_checkpoint(isolate);
        let msg =
            MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.caught_msg".as_ptr()));
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"Fast API error.".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"std::string(*utf8) == std::string(\"Fast API error.\")");
    }
    // 5. Unwinding an inner secondary stack across a stack boundary via
    // unwind_and_find_handler() inside an API callback must restore
    // thread_local_top()->central_stack_sp to the outer secondary stack's entry
    // SP, so a subsequent direct throw from that API callback is still
    // preprocessed.
    {
        rt::object!(
            stress_switch = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).stress_wasm_stack_switching, true)
        );
        MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"const stress_bytes = new Uint8Array([  0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,  1, ...vec(1, 0x60, 0, 0),  3, ...vec(1, 0),  7, ...vec(1, ...str('stress_throw'), 0, 0),  10, ...vec(1, ...vec(0, 0x00, 0x0b))]);globalThis.stress_throw =    new WebAssembly.Instance(new WebAssembly.Module(stress_bytes))        .exports.stress_throw;globalThis.caught_msg = '';new MyClass(() => {  promising_call_fast(3).then(e => {    globalThis.caught_msg = e.message;  });}, false);".as_ptr()));
        Isolate::perform_microtask_checkpoint(isolate);
        let msg =
            MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(ctx, c"globalThis.caught_msg".as_ptr()));
        rt::object!(utf8 = Utf8Value::construct(isolate, msg));
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), Utf8Value::deref(utf8), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"UnwindHolder:prop:NamedGetter: After nested unwind.".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            })
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"std::string(*utf8) == std::string(\"UnwindHolder:prop:NamedGetter: After nested unwind.\")"
        );
    }
    Isolate::set_exception_propagation_callback(isolate, None);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmSecondaryStackExceptionThread {
    pub base: SandboxableThread,
    pub reserved_pages: *mut rt::c_void,
    pub reserve_size: usize,
}

impl WasmSecondaryStackExceptionThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxableThread::destroy(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, reserved_pages: *mut rt::c_void, reserve_size: usize) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"WasmSecondaryStackExceptionThread".as_ptr(), 16 * 1024 * 1024),
        );
        (*this).base.base.vptr = &raw const WASM_SECONDARY_STACK_EXCEPTION_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).reserved_pages = reserved_pages;
        (*this).reserve_size = reserve_size;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            run_preprocess_exception_on_wasm_secondary_stack_test(
                isolate,
                (*this).reserved_pages,
                (*this).reserve_size,
            );
        }
        Isolate::dispose(isolate);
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
    unsafe fn destroy(this: *mut WasmSecondaryStackExceptionThread) { WasmSecondaryStackExceptionThread::destroy(this) }
}

pub static WASM_SECONDARY_STACK_EXCEPTION_THREAD_VTABLE: rt::Const<(
    rt::VTable<WasmSecondaryStackExceptionThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmSecondaryStackExceptionThreadVtable {
        destroy: WasmSecondaryStackExceptionThread::destroy,
        delete: |p0| unsafe {
            WasmSecondaryStackExceptionThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: WasmSecondaryStackExceptionThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

pub unsafe fn test_preprocess_exception_on_wasm_secondary_stack() {
    if (*V8_FLAGS.p()).jitless.to_bool() || FlagValues::WASM_JITLESS.to_bool() {
        return;
    }
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).experimental_report_exceptions_from_callbacks, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).wasm_unsafe_fast_api_wrapper, true);
    // Test on a worker thread after freeing reserved pages above its stack,
    // placing the JSPI secondary stack at a higher address than the central stack
    // (reproducing crbug.com/575939904).
    let allocator = get_platform_page_allocator();
    let page_size: usize = ((**(allocator as *const *const PageAllocatorVtable)).allocate_page_size)(allocator);
    let reserve_size = (16i32 * 1024 * 1024) as usize;
    let reserved_pages: *mut rt::c_void = ((**(allocator as *const *const PageAllocatorVtable)).allocate_pages)(
        allocator,
        std::ptr::null_mut::<rt::c_void>(),
        reserve_size,
        page_size,
        PageAllocatorPermission::NoAccess as u32,
    );
    rt::object!(thread = WasmSecondaryStackExceptionThread::construct(reserved_pages, reserve_size));
    check!(Thread::start(&raw mut (*thread).base.base), c"thread.Start()");
    Thread::join(&raw mut (*thread).base.base);
    // Also test with the JSPI secondary stack mapped below the main thread's
    // central stack.
    run_preprocess_exception_on_wasm_secondary_stack_test(CcTest::isolate(), std::ptr::null_mut::<rt::c_void>(), 0);
}

pub static REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_preprocess_exception_on_wasm_secondary_stack() {
    CcTest::construct(
        REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK.p(),
        Some(test_preprocess_exception_on_wasm_secondary_stack),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"PreprocessExceptionOnWasmSecondaryStack".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_PREPROCESS_EXCEPTION_ON_WASM_SECONDARY_STACK.p());
}

pub unsafe fn build_wrapped_object(isolate: *mut Isolate, data: *mut ShouldInterceptData) -> Local<Object> {
    let templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const templ), 1);
    let instance = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const templ),
        Isolate::get_current_context(isolate),
    ));
    Object::set_aligned_pointer_in_internal_field(
        Local::<Object>::arrow(&raw const instance),
        0,
        data as *mut rt::c_void,
        API_INTERCEPTOR_TAG,
    );
    instance
}

pub unsafe fn get_wrapped_object(data: Local<Data>) -> *mut ShouldInterceptData {
    Object::get_aligned_pointer_from_internal_field(
        Local::<Object>::arrow(&data.as_value().as_()),
        0,
        API_INTERCEPTOR_TAG,
    ) as *mut ShouldInterceptData
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShouldInterceptData {
    pub value: i32,
    pub should_intercept: bool,
}

pub unsafe fn should_named_getter_interceptor(
    name: Local<Name>,
    info: *const PropertyCallbackInfo<Value>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            should_named_getter_interceptor_plain as unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    let data = get_wrapped_object(PropertyCallbackInfo::<Value>::data_v2::<
        { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX },
    >(info));
    if !(*data).should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num((*data).value as f64),
    );
    Intercepted::Yes
}

pub unsafe fn should_named_getter_interceptor_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    should_named_getter_interceptor(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn should_indexed_getter_interceptor(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Value>, Value>(
        info,
        rt::fn_address(
            should_indexed_getter_interceptor_plain as unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> u32,
        ),
    );
    let data = get_wrapped_object(PropertyCallbackInfo::<Value>::data_v2::<
        { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX },
    >(info));
    if !(*data).should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num((*data).value as f64),
    );
    Intercepted::Yes
}

pub unsafe fn should_indexed_getter_interceptor_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    should_indexed_getter_interceptor(p0, p1) as u32
}

pub unsafe fn should_named_setter_interceptor(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    check_return_value::<PropertyCallbackInfo<Boolean>, Boolean>(
        info,
        rt::fn_address(
            should_named_setter_interceptor_plain
                as unsafe fn(usize, usize, *const PropertyCallbackInfo<Boolean>) -> u32,
        ),
    );
    let data = get_wrapped_object(PropertyCallbackInfo::<Boolean>::data_v2::<
        { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX },
    >(info));
    if !(*data).should_intercept {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info));
    if Value::is_int32(Local::<Value>::arrow(&raw const value)) {
        use_2!(Use::new::<bool>(&mut Maybe::<i32>::to(
            &Value::int32_value(Local::<Value>::arrow(&raw const value), context),
            &raw mut (*data).value
        )));
    }
    Intercepted::Yes
}

pub unsafe fn should_named_setter_interceptor_plain(
    p0: usize,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    should_named_setter_interceptor(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn test_non_masking_interceptor_own_property(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    if with_setter {
        conf.setter = Some(should_named_setter_interceptor_plain);
    }
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut intercept_data));
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(interceptor),
    ));
    let i_interceptor = Utils::open_handle_object(Local::<Object>::deref(&raw const interceptor));
    compile_run_str(c"function get() { return obj.whatever; } function set(v) { obj.whatever = v; } function trainICs() {   for (var i = 0; i < 20; i++) {    var v = get();    set(v);  }}trainICs();".as_ptr());
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    expect_int32(c"obj.whatever".as_ptr(), 239);
    expect_int32(c"get()".as_ptr(), 239);
    compile_run_str(c"obj.whatever = 4;".as_ptr());
    if with_setter {
        check_eq!(
            Map::number_of_own_descriptors(HeapObject::map(i_interceptor.arrow().arrow() as *const HeapObject).arrow()),
            0,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 0"
        );
        check_eq!(intercept_data.value, 4, c"intercept_data.value == 4");
        expect_int32(c"obj.whatever".as_ptr(), 4);
        // Store through IC should also trigger setter callback.
        compile_run_str(c"set(44);".as_ptr());
        check_eq!(intercept_data.value, 44, c"intercept_data.value == 44");
        expect_int32(c"obj.whatever".as_ptr(), 44);
    } else {
        // No interceptor setter -> store adds property to the receiver.
        check_eq!(
            Map::number_of_own_descriptors(HeapObject::map(i_interceptor.arrow().arrow() as *const HeapObject).arrow()),
            1,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 1"
        );
        check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
        // obj.whatever exists, thus it is not affected by the non-masking
        // interceptor.
        expect_int32(c"obj.whatever".as_ptr(), 4);
        // Stores through ICs should also store to the object.
        compile_run_str(c"trainICs(); set(55);".as_ptr());
        check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
        expect_int32(c"obj.whatever".as_ptr(), 55);
    }
    intercept_data.value = 1239;
    compile_run_str(c"delete obj.whatever;".as_ptr());
    expect_int32(c"obj.whatever".as_ptr(), 1239);
    expect_int32(c"get()".as_ptr(), 1239);
    if with_setter {
        // If the store is not intercepted then the property should be added to
        // receiver.
        intercept_data.should_intercept = false;
        check_eq!(
            Map::number_of_own_descriptors(HeapObject::map(i_interceptor.arrow().arrow() as *const HeapObject).arrow()),
            0,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 0"
        );
        // compile_run("obj.whatever = 257;");
        compile_run_str(c"set(257);".as_ptr());
        check_eq!(
            Map::number_of_own_descriptors(HeapObject::map(i_interceptor.arrow().arrow() as *const HeapObject).arrow()),
            1,
            c"i_interceptor->map()->NumberOfOwnDescriptors() == 1"
        );
        intercept_data.should_intercept = true;
        expect_int32(c"obj.whatever".as_ptr(), 257);
        check_eq!(intercept_data.value, 1239, c"intercept_data.value == 1239");
    }
}

pub unsafe fn test_non_masking_interceptor_with_setter_own_property() {
    test_non_masking_interceptor_own_property(true);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_with_setter_own_property() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY.p(),
        Some(test_non_masking_interceptor_with_setter_own_property),
        c"NonMaskingInterceptorWithSetterOwnProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_with_setter_own_property() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_OWN_PROPERTY.p(),
        Some(test_non_masking_interceptor_with_setter_own_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithSetterOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p(),
        Some(test_non_masking_interceptor_without_setter_own_property),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_without_setter_own_property() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p(),
        Some(test_non_masking_interceptor_without_setter_own_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithoutSetterOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_OWN_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_prototype_property(with_setter: bool) {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    if with_setter {
        conf.setter = Some(should_named_setter_interceptor_plain);
    }
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut intercept_data));
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(interceptor),
    ));
    // [[Get]]
    expect_int32(c"obj.whatever".as_ptr(), 239);
    compile_run_str(c"obj.__proto__ = {'whatever': 4};".as_ptr());
    expect_int32(c"obj.whatever".as_ptr(), 4);
    compile_run_str(c"delete obj.__proto__.whatever;".as_ptr());
    expect_int32(c"obj.whatever".as_ptr(), 239);
    // [[Set]]
    compile_run_str(c"obj.__proto__ = {'whatever': 77};".as_ptr());
    compile_run_str(c"obj.whatever = 5;".as_ptr());
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    compile_run_str(c"delete obj.__proto__.whatever;".as_ptr());
    compile_run_str(c"obj.whatever = 7;".as_ptr());
    expect_int32(c"obj.whatever".as_ptr(), 7);
    // Regardless of the setter existence, the property was already added to
    // the receiver.
    check_eq!(intercept_data.value, 239, c"intercept_data.value == 239");
    if with_setter {
        // Delete property on receiver to make stores trigger the setter again.
        compile_run_str(c"delete obj.whatever;".as_ptr());
        compile_run_str(c"obj.whatever = 157;".as_ptr());
        check_eq!(intercept_data.value, 157, c"intercept_data.value == 157");
        expect_int32(c"obj.whatever".as_ptr(), 157);
        intercept_data.should_intercept = false;
        compile_run_str(c"obj.whatever = 257;".as_ptr());
    }
}

pub unsafe fn test_non_masking_interceptor_with_setter_prototype_property() {
    test_non_masking_interceptor_prototype_property(true);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_with_setter_prototype_property() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY.p(),
        Some(test_non_masking_interceptor_with_setter_prototype_property),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_with_setter_prototype_property() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITH_SETTER_PROTOTYPE_PROPERTY.p(),
        Some(test_non_masking_interceptor_with_setter_prototype_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithSetterPrototypeProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p(),
        Some(test_non_masking_interceptor_without_setter_prototype_property),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_without_setter_prototype_property() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p(),
        Some(test_non_masking_interceptor_without_setter_prototype_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorWithoutSetterPrototypeProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_WITHOUT_SETTER_PROTOTYPE_PROPERTY.p());
}

pub unsafe fn test_non_masking_interceptor_prototype_property_ic() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut intercept_data));
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(interceptor),
    ));
    compile_run_str(c"outer = {};outer.__proto__ = obj;function f(obj) {  var x;  for (var i = 0; i < 4; i++) {    x = obj.whatever;  }  return x;}".as_ptr());
    // Receiver == holder.
    compile_run_str(c"obj.__proto__ = null;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 239);
    expect_int32(c"f(outer)".as_ptr(), 239);
    // Receiver != holder.
    compile_run_str(c"Object.setPrototypeOf(obj, {});".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 239);
    expect_int32(c"f(outer)".as_ptr(), 239);
    // Masked value on prototype.
    compile_run_str(c"obj.__proto__.whatever = 4;".as_ptr());
    compile_run_str(c"obj.__proto__.__proto__ = { 'whatever' : 5 };".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 4);
    expect_int32(c"f(outer)".as_ptr(), 4);
    // Masked value on prototype prototype.
    compile_run_str(c"delete obj.__proto__.whatever;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 5);
    expect_int32(c"f(outer)".as_ptr(), 5);
    // Reset.
    compile_run_str(c"delete obj.__proto__.__proto__.whatever;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 239);
    expect_int32(c"f(outer)".as_ptr(), 239);
    // Masked value on self.
    compile_run_str(c"obj.whatever = 4;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 4);
    expect_int32(c"f(outer)".as_ptr(), 4);
    // Reset.
    compile_run_str(c"delete obj.whatever;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 239);
    expect_int32(c"f(outer)".as_ptr(), 239);
    compile_run_str(c"outer.whatever = 4;".as_ptr());
    expect_int32(c"f(obj)".as_ptr(), 239);
    expect_int32(c"f(outer)".as_ptr(), 4);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_prototype_property_ic() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p(),
        Some(test_non_masking_interceptor_prototype_property_ic),
        c"NonMaskingInterceptorPrototypePropertyIC".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_prototype_property_ic() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p(),
        Some(test_non_masking_interceptor_prototype_property_ic),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorPrototypePropertyIC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_PROTOTYPE_PROPERTY_IC.p());
}

pub unsafe fn test_non_masking_interceptor_own_property_transition() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut intercept_data = rt::room!(ShouldInterceptData);
    intercept_data.value = 239;
    intercept_data.should_intercept = true;
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(should_named_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut intercept_data));
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const interceptor_templ), &raw const conf);
    let interceptor = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(interceptor),
    ));
    // Need prototype property to force lookup failure during transition below.
    compile_run_str(c"Object.getPrototypeOf(obj).prop = 42;".as_ptr());
    compile_run_str(c"\n    Object.defineProperty(obj, \"prop\", {\n      get: function () {\n        return 139;\n      }\n    });\n  ".as_ptr());
    expect_int32(c"obj.prop".as_ptr(), 139);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_own_property_transition() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p(),
        Some(test_non_masking_interceptor_own_property_transition),
        c"NonMaskingInterceptorOwnPropertyTransition".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_own_property_transition() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p(),
        Some(test_non_masking_interceptor_own_property_transition),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorOwnPropertyTransition".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_OWN_PROPERTY_TRANSITION.p());
}

pub unsafe fn test_non_masking_indexed_interceptor_own_property() {
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(context);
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
    let proto_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(should_indexed_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut proto_data));
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const proto_templ),
        &raw const conf,
    );
    let proto = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const proto_templ),
        LocalContext::local(context),
    ));
    // Receiver object with a non-masking indexed interceptor.
    let obj_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(should_indexed_getter_interceptor_plain),
        None,
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    conf.data = Local::<Data>::from_local_object(build_wrapped_object(isolate, &raw mut obj_data));
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj_templ),
        &raw const conf,
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
        Local::<ObjectTemplate>::arrow(&raw const obj_templ),
        LocalContext::local(context),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set_prototype(
        Local::<Object>::arrow(&raw const obj),
        LocalContext::local(context),
        Local::<Value>::from_local_object(proto),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    // A second indexed interceptor on the prototype chain is *not* invisible (in
    // contrast to named interceptors). An own-property lookup that skips the
    // receiver's non-masking interceptor must not report the index as an own
    // property of the receiver.
    check!(!v8_run_bool(c"obj.hasOwnProperty(0);".as_ptr()), c"!v8_run_bool(\"obj.hasOwnProperty(0);\")");
    // The non-masking interceptor still serves the value via a regular lookup.
    expect_int32(c"obj[0]".as_ptr(), 239);
}

pub static REGISTER_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_indexed_interceptor_own_property() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p(),
        Some(test_non_masking_indexed_interceptor_own_property),
        c"NonMaskingIndexedInterceptorOwnProperty".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_indexed_interceptor_own_property() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p(),
        Some(test_non_masking_indexed_interceptor_own_property),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingIndexedInterceptorOwnProperty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INDEXED_INTERCEPTOR_OWN_PROPERTY.p());
}

pub unsafe fn concat_named_property_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Return the property name concatenated with itself.
    ReturnValue::<Value>::set_local::<String>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        String::concat(PropertyCallbackInfo::<Value>::get_isolate(info), name.as_string(), name.as_string()),
    );
    Intercepted::Yes
}

pub unsafe fn concat_named_property_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    concat_named_property_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn concat_indexed_property_getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    // Return the double value of the index.
    ReturnValue::<Value>::set_local::<Number>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        v8_num(index.wrapping_add(index) as f64),
    );
    Intercepted::Yes
}

pub unsafe fn concat_indexed_property_getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    concat_indexed_property_getter(p0, p1) as u32
}

pub unsafe fn enum_callback_with_names(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 4);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0)),
            Local::<Value>::from_local(v8_str(c"foo".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_str(\"foo\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1)),
            Local::<Value>::from_local(v8_str(c"bar".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_str(\"bar\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 2)),
            Local::<Value>::from_local(v8_str(c"baz".as_ptr()))
        )),
        c"result ->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_str(\"baz\")) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 3)),
            Local::<Value>::from_local(v8_str(c"10".as_ptr()))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_str(\"10\")) .FromJust()"
    );
    //  Create a holey array.
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::delete(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1))
        )),
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn enum_callback_with_indices(info: *const PropertyCallbackInfo<Array>) {
    ApiTestFuzzer::fuzz();
    let result = Array::make(PropertyCallbackInfo::<Array>::get_isolate(info), 4);
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Array>::get_isolate(info));
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 0)),
            Local::<Value>::from_local_number(v8_num(1e01))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 0), v8_num(10)) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1)),
            Local::<Value>::from_local_number(v8_num(11.0))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 1), v8_num(11)) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 2)),
            Local::<Value>::from_local_number(v8_num(12.0))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 2), v8_num(12)) .FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 3)),
            Local::<Value>::from_local_number(v8_num(14.0))
        )),
        c"result->Set(context, v8::Integer::New(info.GetIsolate(), 3), v8_num(14)) .FromJust()"
    );
    //  Create a holey array.
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::delete(
            Local::<Array>::arrow(&raw const result) as *mut Object,
            context,
            Local::<Value>::from_local_integer(Integer::make(PropertyCallbackInfo::<Array>::get_isolate(info), 1))
        )),
        c"result->Delete(context, v8::Integer::New(info.GetIsolate(), 1)) .FromJust()"
    );
    ReturnValue::<Array>::set_local::<Array>(&mut PropertyCallbackInfo::<Array>::get_return_value(info), result);
}

pub unsafe fn restrictive_named_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    restrictive_named_query(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn restrictive_named_query(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    // Only "foo" is enumerable.
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        Isolate::get_current_context(PropertyCallbackInfo::<Integer>::get_isolate(info)),
        Local::<Value>::from_local_name(property),
    )) {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), DONT_ENUM as i32);
    Intercepted::Yes
}

pub unsafe fn restrictive_indexed_query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
    // Only index 2 and 12 are enumerable.
    if index == 2 || index == 12 {
        ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
        return Intercepted::Yes;
    }
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), DONT_ENUM as i32);
    Intercepted::Yes
}

pub unsafe fn restrictive_indexed_query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    restrictive_indexed_query(p0, p1) as u32
}

/// Regression test for V8 bug 6627.
/// Object.keys() must return enumerable keys only.
pub unsafe fn test_enumerators_and_unenumerable_named_properties() {
    // The enumerator interceptor returns a list
    // of items which are filtered according to the
    // properties defined in the query interceptor.
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(concat_named_property_getter_plain),
            None,
            Some(restrictive_named_query_plain),
            None,
            Some(enum_callback_with_names),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    expect_int32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"baz".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"10".as_ptr());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    expect_false(c"Object.getOwnPropertyDescriptor(obj, 'baz').enumerable".as_ptr());
    expect_int32(c"Object.entries(obj).length".as_ptr(), 1);
    expect_string(c"Object.entries(obj)[0][0]".as_ptr(), c"foo".as_ptr());
    expect_string(c"Object.entries(obj)[0][1]".as_ptr(), c"foofoo".as_ptr());
    expect_int32(c"Object.keys(obj).length".as_ptr(), 1);
    expect_string(c"Object.keys(obj)[0]".as_ptr(), c"foo".as_ptr());
    expect_int32(c"Object.values(obj).length".as_ptr(), 1);
    expect_string(c"Object.values(obj)[0]".as_ptr(), c"foofoo".as_ptr());
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_named_properties() {
    RegisterThreadedTest::construct(
        REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p(),
        Some(test_enumerators_and_unenumerable_named_properties),
        c"EnumeratorsAndUnenumerableNamedProperties".as_ptr(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_named_properties() {
    CcTest::construct(
        REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p(),
        Some(test_enumerators_and_unenumerable_named_properties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableNamedProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES.p());
}

pub unsafe fn query_interceptor_for_foo_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    query_interceptor_for_foo(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn query_interceptor_for_foo(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    // Don't intercept anything except "foo."
    if !Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        Isolate::get_current_context(PropertyCallbackInfo::<Integer>::get_isolate(info)),
        Local::<Value>::from_local_name(property),
    )) {
        return Intercepted::No;
    }
    // "foo" is enumerable.
    ReturnValue::<Integer>::set_i32(&mut PropertyCallbackInfo::<Integer>::get_return_value(info), NONE as i32);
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
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(concat_named_property_getter_plain),
            None,
            Some(query_interceptor_for_foo_plain),
            None,
            Some(enum_callback_with_names),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    expect_int32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"baz".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"10".as_ptr());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    expect_int32(c"Object.keys(obj).length".as_ptr(), 1);
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_named_properties_without_set() {
    RegisterThreadedTest::construct(
        REGISTER_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET.p(),
        Some(test_enumerators_and_unenumerable_named_properties_without_set),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".as_ptr(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_named_properties_without_set() {
    CcTest::construct(
        REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_NAMED_PROPERTIES_WITHOUT_SET.p(),
        Some(test_enumerators_and_unenumerable_named_properties_without_set),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableNamedPropertiesWithoutSet".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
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
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &IndexedPropertyHandlerConfiguration::new(
            Some(concat_indexed_property_getter_plain),
            None,
            Some(restrictive_indexed_query_plain),
            None,
            Some(enum_callback_with_indices),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    expect_int32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"10".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[1]".as_ptr(), c"12".as_ptr());
    expect_string(c"Object.getOwnPropertyNames(obj)[2]".as_ptr(), c"14".as_ptr());
    expect_false(c"Object.getOwnPropertyDescriptor(obj, '10').enumerable".as_ptr());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, '12').enumerable".as_ptr());
    expect_int32(c"Object.entries(obj).length".as_ptr(), 1);
    expect_string(c"Object.entries(obj)[0][0]".as_ptr(), c"12".as_ptr());
    expect_int32(c"Object.entries(obj)[0][1]".as_ptr(), 24);
    expect_int32(c"Object.keys(obj).length".as_ptr(), 1);
    expect_string(c"Object.keys(obj)[0]".as_ptr(), c"12".as_ptr());
    expect_int32(c"Object.values(obj).length".as_ptr(), 1);
    expect_int32(c"Object.values(obj)[0]".as_ptr(), 24);
}

pub static REGISTER_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_unenumerable_indexed_properties() {
    RegisterThreadedTest::construct(
        REGISTER_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p(),
        Some(test_enumerators_and_unenumerable_indexed_properties),
        c"EnumeratorsAndUnenumerableIndexedProperties".as_ptr(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_unenumerable_indexed_properties() {
    CcTest::construct(
        REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p(),
        Some(test_enumerators_and_unenumerable_indexed_properties),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndUnenumerableIndexedProperties".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_UNENUMERABLE_INDEXED_PROPERTIES.p());
}

pub unsafe fn test_enumerators_and_for_in() {
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let obj = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const obj),
        &NamedPropertyHandlerConfiguration::new(
            Some(concat_named_property_getter_plain),
            None,
            Some(restrictive_named_query_plain),
            None,
            Some(named_enum),
            Local::<Data>::new(),
            property_handler_flags::NONE,
        ),
    );
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const obj),
            LocalContext::local(context),
        ))),
    ));
    expect_int32(c"Object.getOwnPropertyNames(obj).length".as_ptr(), 3);
    expect_string(c"Object.getOwnPropertyNames(obj)[0]".as_ptr(), c"foo".as_ptr());
    expect_true(c"Object.getOwnPropertyDescriptor(obj, 'foo').enumerable".as_ptr());
    compile_run_str(c"let concat = '';for(var prop in obj) {  concat += `key:${prop}:value:${obj[prop]}`;}".as_ptr());
    // Check that for...in only iterates over enumerable properties.
    expect_string(c"concat".as_ptr(), c"key:foo:value:foofoo".as_ptr());
}

pub static REGISTER_ENUMERATORS_AND_FOR_IN: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_enumerators_and_for_in() {
    RegisterThreadedTest::construct(
        REGISTER_ENUMERATORS_AND_FOR_IN.p(),
        Some(test_enumerators_and_for_in),
        c"EnumeratorsAndForIn".as_ptr(),
    );
}

pub static REGISTER_TEST_ENUMERATORS_AND_FOR_IN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_enumerators_and_for_in() {
    CcTest::construct(
        REGISTER_TEST_ENUMERATORS_AND_FOR_IN.p(),
        Some(test_enumerators_and_for_in),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"EnumeratorsAndForIn".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ENUMERATORS_AND_FOR_IN.p());
}

pub unsafe fn database_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Value>::get_isolate(info));
    let mut maybe_db = Object::get_real_named_property(
        Local::<Object>::arrow(&PropertyCallbackInfo::<Value>::holder(info)),
        context,
        Local::<Name>::from_local(v8_str(c"db".as_ptr())),
    );
    if maybe_db.is_empty() {
        return Intercepted::No;
    }
    let db = MaybeLocal::<Value>::to_local_checked(&raw mut maybe_db).as_();
    if !Maybe::<bool>::from_just_mut(&mut Object::has(
        Local::<Object>::arrow(&raw const db),
        context,
        Local::<Value>::from_local_name(name),
    )) {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    ReturnValue::<Value>::set_local::<Value>(
        &mut PropertyCallbackInfo::<Value>::get_return_value(info),
        MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const db),
            context,
            Local::<Value>::from_local_name(name),
        )),
    );
    Intercepted::Yes
}

pub unsafe fn database_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    database_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn database_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let context = Isolate::get_current_context(PropertyCallbackInfo::<Boolean>::get_isolate(info));
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<Name>::arrow(&raw const name) as *const Value,
        context,
        Local::<Value>::from_local(v8_str(c"db".as_ptr())),
    )) {
        return Intercepted::No;
    }
    // Side effects are allowed only when the property is present or throws.
    ApiTestFuzzer::fuzz();
    let db = MaybeLocal::<Value>::to_local_checked(&mut Object::get_real_named_property(
        Local::<Object>::arrow(&PropertyCallbackInfo::<Boolean>::holder(info)),
        context,
        Local::<Name>::from_local(v8_str(c"db".as_ptr())),
    ))
    .as_();
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&raw const db),
        context,
        Local::<Value>::from_local_name(name),
        value,
    ));
    Intercepted::Yes
}

pub unsafe fn database_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    database_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn test_non_masking_interceptor_global_eval_regression() {
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = NamedPropertyHandlerConfiguration::new(
        Some(database_getter_plain),
        Some(database_setter_plain),
        None,
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.flags = property_handler_flags::NON_MASKING;
    ObjectTemplate::set_handler(Local::<ObjectTemplate>::arrow(&raw const interceptor_templ), &raw const conf);
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"intercepted_1".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"intercepted_2".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    // Init dbs.
    compile_run_str(c"intercepted_1.db = {};intercepted_2.db = {};".as_ptr());
    expect_int32(c"var obj = intercepted_1;obj.x = 4;eval('obj.x');eval('obj.x');eval('obj.x');obj = intercepted_2;obj.x = 9;eval('obj.x');".as_ptr(), 9);
}

pub static REGISTER_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_non_masking_interceptor_global_eval_regression() {
    RegisterThreadedTest::construct(
        REGISTER_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p(),
        Some(test_non_masking_interceptor_global_eval_regression),
        c"NonMaskingInterceptorGlobalEvalRegression".as_ptr(),
    );
}

pub static REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_non_masking_interceptor_global_eval_regression() {
    CcTest::construct(
        REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p(),
        Some(test_non_masking_interceptor_global_eval_regression),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"NonMaskingInterceptorGlobalEvalRegression".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_NON_MASKING_INTERCEPTOR_GLOBAL_EVAL_REGRESSION.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayLike {
    pub data: VectorI32Allocator,
    pub index_of_count: u32,
}

impl ArrayLike {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: VectorI32Allocator::new(), index_of_count: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorI32Allocator::destroy(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn getter(index: u32, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
        let data = &raw mut (*get_data::<
            PropertyCallbackInfo<Value>,
            Self,
            { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX },
        >(info))
        .data;
        if (index as usize) < VectorI32Allocator::size(data) {
            ReturnValue::<Value>::set_i32(
                &mut PropertyCallbackInfo::<Value>::get_return_value(info),
                *VectorI32Allocator::index(data, index as usize),
            );
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn getter_plain(p0: u32, p1: *const PropertyCallbackInfo<Value>) -> u32 { Self::getter(p0, p1) as u32 }

    #[inline]
    pub unsafe fn query(index: u32, info: *const PropertyCallbackInfo<Integer>) -> Intercepted {
        let data = &raw mut (*get_data::<
            PropertyCallbackInfo<Integer>,
            Self,
            { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX },
        >(info))
        .data;
        if (index as usize) < VectorI32Allocator::size(data) {
            return Intercepted::Yes;
        }
        Intercepted::No
    }

    pub unsafe fn query_plain(p0: u32, p1: *const PropertyCallbackInfo<Integer>) -> u32 { Self::query(p0, p1) as u32 }

    #[inline]
    pub unsafe fn index_of(
        value: Local<Value>,
        mut start_index: u32,
        mut end_index: u32,
        in_out_length: *mut u32,
        info: *const PropertyCallbackInfo<()>,
    ) -> u32 {
        let self_ =
            get_data::<PropertyCallbackInfo<()>, Self, { PropertyCallbackInfo::<()>::CALLBACK_INFO_INDEX }>(info);
        (*self_).index_of_count = (*self_).index_of_count.wrapping_add(1);
        let context = Isolate::get_current_context(PropertyCallbackInfo::<()>::get_isolate(info));
        let data = &raw mut (*self_).data;
        let length = VectorI32Allocator::size(data) as u32;
        *in_out_length = length;
        // This array contains only int32_t values.
        if !Value::is_int32(Local::<Value>::arrow(&raw const value)) {
            return MAX_UINT32;
        }
        let needle = Int32::value(Local::<Int32>::arrow(&MaybeLocal::<Int32>::to_local_checked(&mut Value::to_int32(
            Local::<Value>::arrow(&raw const value),
            context,
        ))));
        // Cap the indices, in case the builtin used arbitrary "length" value.
        start_index = start_index.min(length);
        end_index = end_index.min(length);
        let begin = VectorI32Allocator::begin(data).add(start_index as isize);
        let end = VectorI32Allocator::begin(data).add(end_index as isize);
        let iter = find_ptr___wrap_iter_6::<i32>(begin, end, needle);
        if eq_wrap_iter::<i32>(iter, VectorI32Allocator::end(data)) {
            return MAX_UINT32;
        }
        distance_4::<__wrap_iter<*mut i32>, *mut i32>(VectorI32Allocator::begin(data), iter) as u32
    }

    pub unsafe fn index_of_plain(
        p0: usize,
        p1: u32,
        p2: u32,
        p3: *mut u32,
        p4: *const PropertyCallbackInfo<()>,
    ) -> u32 {
        Self::index_of(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn length_getter(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) {
        let self_ =
            get_data::<PropertyCallbackInfo<Value>, Self, { PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info);
        ReturnValue::<Value>::set_u32(
            &mut PropertyCallbackInfo::<Value>::get_return_value(info),
            VectorI32Allocator::size(&raw const (*self_).data) as u32,
        );
    }

    pub unsafe fn length_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
        Self::length_getter(rt::same_bytes(p0), p1)
    }
}

impl rt::Destroy for ArrayLike {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrayLike) { ArrayLike::destroy(this) }
}

pub unsafe fn test_array_like_interceptor() {
    let isolate = CcTest::isolate();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).fast_api_indexof, true);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        context = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let n: usize = 512;
    rt::scoped!(ArrayLike, array_like = ArrayLike::new());
    VectorI32Allocator::reserve(&raw mut array_like.data, n);
    for i in 0..n {
        VectorI32Allocator::push_back_move_move(&raw mut array_like.data, (i + 15) as i32);
    }
    let interceptor_templ = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    let mut conf = IndexedPropertyHandlerConfiguration::new(
        Some(ArrayLike::getter_plain),
        None,
        Some(ArrayLike::query_plain),
        None,
        None,
        Local::<Data>::new(),
        property_handler_flags::NONE,
    );
    conf.index_of = Some(ArrayLike::index_of_plain);
    conf.data = Local::<Data>::from_local_external(make_data(isolate, &raw mut array_like as *mut rt::c_void));
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
        &raw const conf,
    );
    Template::set_native_data_property(
        Local::<ObjectTemplate>::arrow(&raw const interceptor_templ) as *mut Template,
        Local::<Name>::from_local(v8_str(c"length".as_ptr())),
        Some(ArrayLike::length_getter_plain),
        None,
        conf.data,
        READ_ONLY,
        SideEffectType::HasNoSideEffect,
        SideEffectType::HasSideEffect,
    );
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(context))),
        LocalContext::local(context),
        Local::<Value>::from_local(v8_str(c"interceptor".as_ptr())),
        Local::<Value>::from_local_object(MaybeLocal::<Object>::to_local_checked(&mut ObjectTemplate::new_instance(
            Local::<ObjectTemplate>::arrow(&raw const interceptor_templ),
            LocalContext::local(context),
        ))),
    ));
    expect_int32(c"interceptor.length".as_ptr(), n as i32);
    expect_int32(c"interceptor[153-15]".as_ptr(), 153);
    expect_int32(c"Array.prototype.indexOf.call(interceptor, 153);".as_ptr(), 153 - 15);
    let _cmp = cmp_eq_impl_13::<u32, i32>(array_like.index_of_count, 1);
    rt::check!(_cmp, v8_fatal, c"array_like.index_of_count_ == 1");
}

pub static REGISTER_ARRAY_LIKE_INTERCEPTOR: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_array_like_interceptor() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_LIKE_INTERCEPTOR.p(),
        Some(test_array_like_interceptor),
        c"ArrayLikeInterceptor".as_ptr(),
    );
}

pub static REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_array_like_interceptor() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR.p(),
        Some(test_array_like_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ArrayLikeInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_LIKE_INTERCEPTOR.p());
}

pub const CALLS_TAG: u16 = 15;

pub unsafe fn regress42204611_getter(name: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let calls = External::value(
        Local::<External>::arrow(
            &PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
                .as_external(),
        ),
        CALLS_TAG,
    ) as *mut VectorStringAllocator;
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"getter".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::push_back_move_string_basic_string(calls, t.live());
    }
    Intercepted::No
}

pub unsafe fn regress42204611_getter_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    regress42204611_getter(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn regress42204611_setter(
    name: Local<Name>,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let calls = External::value(
        Local::<External>::arrow(
            &PropertyCallbackInfo::<Boolean>::data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info)
                .as_external(),
        ),
        CALLS_TAG,
    ) as *mut VectorStringAllocator;
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"setter".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::push_back_move_string_basic_string(calls, t.live());
    }
    Intercepted::No
}

pub unsafe fn regress42204611_setter_plain(p0: usize, p1: usize, p2: *const PropertyCallbackInfo<Boolean>) -> u32 {
    regress42204611_setter(rt::same_bytes(p0), rt::same_bytes(p1), p2) as u32
}

pub unsafe fn regress42204611_definer(
    name: Local<Name>,
    descriptor: *const PropertyDescriptor,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    let calls = External::value(
        Local::<External>::arrow(
            &PropertyCallbackInfo::<Boolean>::data_v2::<{ PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info)
                .as_external(),
        ),
        CALLS_TAG,
    ) as *mut VectorStringAllocator;
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"definer".as_ptr(), rt::zeroed!(allocator<i8>));
        VectorStringAllocator::push_back_move_string_basic_string(calls, t.live());
    }
    Intercepted::No
}

pub unsafe fn regress42204611_definer_plain(
    p0: usize,
    p1: *const PropertyDescriptor,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    regress42204611_definer(rt::same_bytes(p0), p1, p2) as u32
}

/// Regression test for crbug.com/42204611
pub unsafe fn test_regress42204611() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(VectorStringAllocator, calls = VectorStringAllocator::new());
    let calls_ext = External::make(CcTest::isolate(), &raw mut calls as *mut rt::c_void, CALLS_TAG);
    let object_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const object_template),
        &NamedPropertyHandlerConfiguration::with_definer(
            Some(regress42204611_getter_plain),
            Some(regress42204611_setter_plain),
            None,
            None,
            None,
            Some(regress42204611_definer_plain),
            Local::<Data>::from_local_external(calls_ext),
            property_handler_flags::NON_MASKING | property_handler_flags::HAS_NO_SIDE_EFFECT,
        ),
    );
    let ctx = Context::make(
        CcTest::isolate(),
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(object_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    {
        rt::object!(scope = ContextScope::construct(ctx));
        compile_run_str(c"Object.defineProperty(globalThis, 'key', {  value: 9, enumerable: true, configurable: true, writable: true})".as_ptr());
    }
    // We should intercept:
    //   1. The getter when getting the current property attributes,
    //   2. The definer when trying to intercept the define itself,
    //   3. The setter when applying the property descriptor.
    let _cmp: bool = {
        rt::temp!(t, [basic_string<i8>; 3]);
        rt::temp!(t_2, VectorStringAllocator);
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            t_2.p(),
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c"getter".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(a.add(1), c"definer".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(a.add(2), c"setter".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                } as *const basic_string<i8>,
                __size: 3,
            },
        );
        cmp_eq_impl_string(&raw const calls, t_2.live())
    };
    rt::check!(_cmp, v8_fatal, c"calls == std::vector<std::string>({\"getter\", \"definer\", \"setter\"})");
}

pub static REGISTER_REGRESS42204611: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_regress42204611() {
    RegisterThreadedTest::construct(
        REGISTER_REGRESS42204611.p(),
        Some(test_regress42204611),
        c"Regress42204611".as_ptr(),
    );
}

pub static REGISTER_TEST_REGRESS42204611: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress42204611() {
    CcTest::construct(
        REGISTER_TEST_REGRESS42204611.p(),
        Some(test_regress42204611),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"Regress42204611".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS42204611.p());
}

pub unsafe fn throwing_query_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    throwing_query_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn throwing_query_callback(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    ApiTestFuzzer::fuzz();
    let throw_on_query =
        *get_data::<PropertyCallbackInfo<Integer>, bool, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(
            info,
        );
    if !throw_on_query {
        return Intercepted::No;
    }
    let isolate = PropertyCallbackInfo::<Integer>::get_isolate(info);
    let context = Isolate::get_current_context(isolate);
    if Maybe::<bool>::from_just_mut(&mut Value::equals(
        Local::<String>::arrow(&v8_str(c"foo".as_ptr())) as *const Value,
        context,
        Local::<Value>::from_local_name(property),
    )) {
        Isolate::throw_exception(isolate, Local::<Value>::from_local(v8_str(c"interceptor exception".as_ptr())));
        return Intercepted::Yes;
    }
    Intercepted::No
}

pub unsafe fn test_has_own_property_with_interceptor_throw() {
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
    let instance_templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const fun_templ));
    let mut throw_on_query = false;
    let data = make_data(isolate, &raw mut throw_on_query as *mut rt::c_void);
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const instance_templ),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(throwing_query_callback_plain),
            None,
            None,
            Local::<Data>::from_local_external(data),
            property_handler_flags::NONE,
        ),
    );
    let function = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
        Local::<FunctionTemplate>::arrow(&raw const fun_templ),
        LocalContext::local(env),
    ));
    let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&raw const function),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    // Turn off throw while installing property behind masking interceptor.
    throw_on_query = false;
    check!(
        Maybe::<bool>::from_just_mut(&mut Object::set(
            Local::<Object>::arrow(&raw const obj),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
            Local::<Value>::from_local_number(v8_num(42.0))
        )),
        c"obj->Set(env.local(), v8_str(\"foo\"), v8_num(42)).FromJust()"
    );
    throw_on_query = true;
    // Check hasOwnProperty via api.
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = Object::has_own_property(
            Local::<Object>::arrow(&raw const obj),
            LocalContext::local(env),
            Local::<Name>::from_local(v8_str(c"foo".as_ptr())),
        );
        check!(result.is_nothing(), c"result.IsNothing()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&TryCatch::exception(try_catch)),
                Local::<Value>::from_local(v8_str(c"interceptor exception".as_ptr()))
            ),
            c"try_catch.Exception()->StrictEquals(v8_str(\"interceptor exception\"))"
        );
    }
    // Check hasOwnProperty via js.
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        let result = compile_run_str(
            c"\n      var r;\n      try { r = obj.hasOwnProperty('foo'); } catch(e) { r = e; }\n      r;\n    "
                .as_ptr(),
        );
        check!(
            Value::strict_equals(
                Local::<Value>::arrow(&raw const result),
                Local::<Value>::from_local(v8_str(c"interceptor exception".as_ptr()))
            ),
            c"result->StrictEquals(v8_str(\"interceptor exception\"))"
        );
    }
}

pub static REGISTER_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_has_own_property_with_interceptor_throw() {
    RegisterThreadedTest::construct(
        REGISTER_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW.p(),
        Some(test_has_own_property_with_interceptor_throw),
        c"HasOwnPropertyWithInterceptorThrow".as_ptr(),
    );
}

pub static REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_has_own_property_with_interceptor_throw() {
    CcTest::construct(
        REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW.p(),
        Some(test_has_own_property_with_interceptor_throw),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"HasOwnPropertyWithInterceptorThrow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_HAS_OWN_PROPERTY_WITH_INTERCEPTOR_THROW.p());
}

pub unsafe fn reenter_on_lexical_query_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    reenter_on_lexical_query(rt::same_bytes(p0), p1) as u32
}

/// Query interceptor that, on the outer script's first lexical name, re-enters
/// V8 to compile an inner script declaring c_0..c_9. That inner script grows the
/// (full) ScriptContextTable into a fresh, larger table.
pub unsafe fn reenter_on_lexical_query(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::get_isolate(info);
    rt::object!(name = Utf8Value::construct(isolate, Local::<Value>::from_local_name(property)));
    if Utf8Value::deref(name).is_null() || strncmp(Utf8Value::deref(name), c"v_".as_ptr(), 2) != 0 {
        return Intercepted::No;
    }
    rt::object!(basic_string<i8>, inner = <basic_string<i8>>::construct());
    for i in 0..9i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_3.p(),
                {
                    add_str_move(t_2.p(), c"let c_".as_ptr(), {
                        string::to_string(t.p(), i);
                        t.live()
                    });
                    t_2.live()
                },
                c" = 0;\n".as_ptr(),
            );
            <basic_string<i8>>::add_assign(inner, t_3.live());
        }
    }
    <basic_string<i8>>::add_assign_2(inner, c"let c_9 = 1234;\n".as_ptr());
    compile_run_str(<basic_string<i8>>::c_str(inner));
    Intercepted::No
}

/// Adds script contexts until the native context's ScriptContextTable is full,
/// so that the next new_script_context grows (and reallocates) it.
pub unsafe fn fill_script_context_table_to_capacity(context: Local<Context>) {
    let mut i: i32 = 0;
    loop {
        let i_context = DirectHandle::<contexts::Context>::from_direct_handle_native_context(
            Utils::open_direct_handle_context(Local::<Context>::deref(&raw const context)),
        );
        let table = contexts::Context::script_context_table(
            contexts::Context::native_context(i_context.arrow().arrow().arrow()).arrow() as *const contexts::Context,
        );
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ScriptContextTable::length(
            table.arrow(),
            ACQUIRE_LOAD,
        )) as i32;
        let capacity = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
            &mut TaggedArrayBaseScriptContextTable::capacity(table.arrow() as *const TaggedArrayBaseScriptContextTable),
        ) as i32;
        if length > 0 && length == capacity {
            break;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                t_3.p(),
                {
                    add_str_move(t_2.p(), c"let d_".as_ptr(), {
                        string::to_string(t.p(), i);
                        t.live()
                    });
                    t_2.live()
                },
                c" = 0;".as_ptr(),
            );
            compile_run_str(<basic_string<i8>>::c_str(t_3.live()));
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
    let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const global_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(reenter_on_lexical_query_plain),
            None,
            None,
            Local::<Data>::from_local_value(Local::<Value>::new()),
            property_handler_flags::HAS_DONT_DELETE_PROPERTY,
        ),
    );
    let context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(global_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    fill_script_context_table_to_capacity(context);
    // Compiling the outer script grabs a handle to the now-full table and, via
    // the clash check for `v_0`, re-enters V8 through the interceptor, which
    // declares an inner script (c_0..c_9) that grows and replaces the table.
    compile_run_str(c"let v_0 = 0;".as_ptr());
    // Both the inner script's lexicals and the outer script's must survive: with
    // the stale-handle bug the outer Add dropped the inner script's context, so
    // c_9 was lost entirely.
    check_eq!(1234, v8_run_int32(c"c_9".as_ptr()), c"1234 == v8_run_int32(\"c_9\")");
    check_eq!(0, v8_run_int32(c"v_0".as_ptr()), c"0 == v8_run_int32(\"v_0\")");
}

pub static REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_context_table_reentrancy() {
    CcTest::construct(
        REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY.p(),
        Some(test_script_context_table_reentrancy),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ScriptContextTableReentrancy".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANCY.p());
}

pub unsafe fn reenter_and_declare_earlier_name_plain(p0: usize, p1: *const PropertyCallbackInfo<Integer>) -> u32 {
    reenter_and_declare_earlier_name(rt::same_bytes(p0), p1) as u32
}

/// Query interceptor that, the first time it sees the outer script's second
/// lexical name `b`, re-enters V8 to declare `a` -- a name the outer clash
/// check has already passed by then.
pub unsafe fn reenter_and_declare_earlier_name(
    property: Local<Name>,
    info: *const PropertyCallbackInfo<Integer>,
) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Integer>::get_isolate(info);
    rt::object!(name = Utf8Value::construct(isolate, Local::<Value>::from_local_name(property)));
    if Utf8Value::deref(name).is_null() || strcmp(Utf8Value::deref(name), c"b".as_ptr()) != 0 {
        return Intercepted::No;
    }
    let declared_a =
        get_data::<PropertyCallbackInfo<Integer>, bool, { PropertyCallbackInfo::<Integer>::CALLBACK_INFO_INDEX }>(info);
    if !*declared_a {
        *declared_a = true;
        compile_run_str(c"let a = 1;".as_ptr());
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
    let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
    ObjectTemplate::set_handler(
        Local::<ObjectTemplate>::arrow(&raw const global_template),
        &NamedPropertyHandlerConfiguration::new(
            None,
            None,
            Some(reenter_and_declare_earlier_name_plain),
            None,
            None,
            Local::<Data>::from_local_external(make_data(isolate, &raw mut declared_a as *mut rt::c_void)),
            property_handler_flags::HAS_DONT_DELETE_PROPERTY,
        ),
    );
    let context = Context::make(
        isolate,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        MaybeLocal::<ObjectTemplate>::from_local(global_template),
        MaybeLocal::<Value>::new(),
        DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        std::ptr::null_mut::<MicrotaskQueue>(),
        DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
    );
    rt::object!(context_scope = ContextScope::construct(context));
    rt::object!(try_catch = TryCatch::construct(isolate));
    compile_run_str(c"let a; let b;".as_ptr());
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(
        Value::is_native_error(Local::<Value>::arrow(&TryCatch::exception(try_catch))),
        c"try_catch.Exception()->IsNativeError()"
    );
    rt::object!(
        message = Utf8Value::construct(
            isolate,
            Local::<Value>::from_local(Message::get(Local::<Message>::arrow(&TryCatch::message(try_catch))))
        )
    );
    check_not_null!(
        strstr(Utf8Value::deref(message), c"has already been declared".as_ptr()),
        c"(strstr(*message, \"has already been declared\")) != nullptr"
    );
    // The re-entrant declaration committed before the outer script was rejected.
    check_eq!(1, v8_run_int32(c"a".as_ptr()), c"1 == v8_run_int32(\"a\")");
}

pub static REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_script_context_table_reentrant_clash() {
    CcTest::construct(
        REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH.p(),
        Some(test_script_context_table_reentrant_clash),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"ScriptContextTableReentrantClash".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SCRIPT_CONTEXT_TABLE_REENTRANT_CLASH.p());
}

pub const DENSE_INTERCEPTOR_LENGTH: u32 = 2;

pub unsafe fn dense_setter_monomorphic_bypass(
    index: u32,
    value: Local<Value>,
    info: *const PropertyCallbackInfo<Boolean>,
) -> Intercepted {
    if index >= DENSE_INTERCEPTOR_LENGTH {
        return Intercepted::No;
    }
    let setter_count =
        get_data::<PropertyCallbackInfo<Boolean>, i32, { PropertyCallbackInfo::<Boolean>::CALLBACK_INFO_INDEX }>(info);
    *setter_count = (*setter_count).wrapping_add(1);
    Intercepted::Yes
}

pub unsafe fn dense_setter_monomorphic_bypass_plain(
    p0: u32,
    p1: usize,
    p2: *const PropertyCallbackInfo<Boolean>,
) -> u32 {
    dense_setter_monomorphic_bypass(p0, rt::same_bytes(p1), p2) as u32
}

pub unsafe fn test_regress_keyed_store_ic_monomorphic_bypass_interceptor() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut setter_count: i32 = 0;
    let templ = FunctionTemplate::make(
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
    ObjectTemplate::set_handler_indexed_property_handler_configuration(
        Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
            &raw const templ,
        ))),
        &IndexedPropertyHandlerConfiguration::new(
            None,
            Some(dense_setter_monomorphic_bypass_plain),
            None,
            None,
            None,
            Local::<Data>::from_local_external(make_data(isolate, &raw mut setter_count as *mut rt::c_void)),
            property_handler_flags::NONE,
        ),
    );
    let obj = MaybeLocal::<Object>::to_local_checked(&mut Function::new_instance(
        Local::<Function>::arrow(&MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const templ),
            LocalContext::local(env),
        ))),
        LocalContext::local(env),
    ));
    Maybe::<bool>::from_just_mut(&mut Object::set(
        Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"obj".as_ptr())),
        Local::<Value>::from_local_object(obj),
    ));
    // Index 2 is outside [0, length), so it is not intercepted and goes to
    // the fast elements backing store (allocating capacity > 2) while making
    // the IC monomorphic with StoreFastElementIC_InBounds.
    // Indices 0 and 1 are in [0, length) and must call the interceptor.
    compile_run_str(c"function f(o, i, v) { o[i] = v; }\n%PrepareFunctionForOptimization(f);\nf(obj, 2, 1);\nf(obj, 0, 2);\nf(obj, 1, 3);\n".as_ptr());
    check_eq!(2, setter_count, c"2 == setter_count");
    check_eq!(1, v8_run_int32(c"obj[2]".as_ptr()), c"1 == v8_run_int32(\"obj[2]\")");
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_str(c"obj[0]".as_ptr()))),
        c"CompileRun(\"obj[0]\")->IsUndefined()"
    );
    check!(
        Value::is_undefined(Local::<Value>::arrow(&compile_run_str(c"obj[1]".as_ptr()))),
        c"CompileRun(\"obj[1]\")->IsUndefined()"
    );
}

pub static REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_regress_keyed_store_ic_monomorphic_bypass_interceptor() {
    CcTest::construct(
        REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR.p(),
        Some(test_regress_keyed_store_ic_monomorphic_bypass_interceptor),
        c"../../test/cctest/test-api-interceptors.cc".as_ptr(),
        c"RegressKeyedStoreICMonomorphicBypassInterceptor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS_KEYED_STORE_IC_MONOMORPHIC_BYPASS_INTERCEPTOR.p());
}
