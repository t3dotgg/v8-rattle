// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-deep-serializer.cc, src/inspector/v8-deep-serializer.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue, Value};
use crate::gen_::src::inspector::protocol::Runtime::{
    TYPE_ENUM_ARRAY, TYPE_ENUM_ARRAYBUFFER, TYPE_ENUM_BIGINT, TYPE_ENUM_BOOLEAN, TYPE_ENUM_DATE, TYPE_ENUM_ERROR,
    TYPE_ENUM_FUNCTION, TYPE_ENUM_GENERATOR, TYPE_ENUM_MAP, TYPE_ENUM_NULL, TYPE_ENUM_NUMBER, TYPE_ENUM_OBJECT,
    TYPE_ENUM_PROMISE, TYPE_ENUM_PROXY, TYPE_ENUM_REGEXP, TYPE_ENUM_SET, TYPE_ENUM_STRING, TYPE_ENUM_SYMBOL,
    TYPE_ENUM_TYPEDARRAY, TYPE_ENUM_UNDEFINED, TYPE_ENUM_WEAKMAP, TYPE_ENUM_WEAKSET,
};
use crate::include::v8_value;
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{DeepSerializationResult, StringView, V8InspectorClient};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{KeyConversionMode, ONLY_ENUMERABLE, Object, SKIP_SYMBOLS};
use crate::include::v8_regexp::RegExp;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::string;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::debug::debug_interface::{get_bigint_string_value, get_inspector};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::src::inspector::string_util::{to_protocol_string, to_string16};
use crate::src::inspector::v8_inspector_impl::V8InspectorImpl;
use crate::src::inspector::v8_serialization_duplicate_tracker::V8SerializationDuplicateTracker;
use crate::src::inspector::value_mirror::{
    MAX_ARRAY_LENGTH, MAX_PROTOCOL_DEPTH, to_protocol_value_context_i32_protocol_value_budget,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::DispatchResponse;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DeepSerializer {
    pub _empty: u8,
}

pub unsafe fn client_for(context: Local<Context>) -> Ptr<V8InspectorClient> {
    get_inspector(Isolate::get_current()).cast::<V8InspectorImpl>().client()
}

pub unsafe fn description_for_date(
    context: Local<Context>,
    date: Local<Date>,
) -> unique_ptr<Value, default_delete<Value>> {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let date_iso_string = date.to_iso_string();
    rt::object!(String16, t = to_protocol_string(isolate, date_iso_string));
    rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(t_2.p())
}

pub unsafe fn description_for_regexp_flags(ret: Ptr<String16>, value: Local<RegExp>) {
    rt::object!(result_string_builder = String16Builder::construct());
    let flags = value.get_flags();
    if (flags & RegExp::HAS_INDICES) as i32 != 0 {
        result_string_builder.append_i8(b'd' as i8);
    }
    if (flags & RegExp::GLOBAL) as i32 != 0 {
        result_string_builder.append_i8(b'g' as i8);
    }
    if (flags & RegExp::IGNORE_CASE) as i32 != 0 {
        result_string_builder.append_i8(b'i' as i8);
    }
    if (flags & RegExp::LINEAR) as i32 != 0 {
        result_string_builder.append_i8(b'l' as i8);
    }
    if (flags & RegExp::MULTILINE) as i32 != 0 {
        result_string_builder.append_i8(b'm' as i8);
    }
    if (flags & RegExp::DOT_ALL) as i32 != 0 {
        result_string_builder.append_i8(b's' as i8);
    }
    if (flags & RegExp::UNICODE) as i32 != 0 {
        result_string_builder.append_i8(b'u' as i8);
    }
    if (flags & RegExp::UNICODE_SETS) as i32 != 0 {
        result_string_builder.append_i8(b'v' as i8);
    }
    if (flags & RegExp::STICKY) as i32 != 0 {
        result_string_builder.append_i8(b'y' as i8);
    }
    result_string_builder.to_string(ret);
}

pub unsafe fn serialize_regexp(
    ret: Ptr<DispatchResponse>,
    value: Local<RegExp>,
    context: Local<Context>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_REGEXP.p()));
        result.set_string(t, t_2);
    }
    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, result_value = DictionaryValue::create());
    let source = value.get_source();
    if !duplicate_tracker.take_characters(source) {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Object is too large to be returned by value".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, unique_ptr<StringValue, default_delete<StringValue>>);
        result_value.set_value(
            {
                t.p().construct_from_str(c"pattern".p());
                t.live()
            },
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                to_protocol_string(t_2.p(), Isolate::get_current(), source);
                *t_3.p().m() = StringValue::create(t_2.live());
                t_3.live()
            }),
        );
    }
    rt::object!(String16, flags = description_for_regexp_flags(value));
    if !flags.is_empty() {
        rt::temp!(t, String16);
        rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
        result_value.set_value(
            {
                t.p().construct_from_str(c"flags".p());
                t.live()
            },
            unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                *t_2.p().m() = StringValue::create(flags);
                t_2.live()
            }),
        );
    }
    {
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(result_value.p()));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_date(
    ret: Ptr<DispatchResponse>,
    value: Local<Date>,
    context: Local<Context>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_DATE.p()));
        result.set_string(t, t_2);
    }
    rt::scoped!(unique_ptr<Value, default_delete<Value>>, date_description = description_for_date(context, value.as__2()));
    {
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::new_move(date_description.p()));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_array_value(
    ret: Ptr<DispatchResponse>,
    value: Local<Array>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<unique_ptr<ListValue, default_delete<ListValue>>>,
) {
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = ListValue::create());
    let length = value.length();
    if length > MAX_ARRAY_LENGTH {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Array length exceeds maximum limit for deep serialization".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    if !duplicate_tracker.take_values(length) {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Object is too large to be returned by value".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    serialized_value.reserve(length.min(1024) as usize);
    let isolate = Isolate::get_current();
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut element_value = Local::<v8_value::Value>::new();
        if !value.get_u32(context, i).to_local(element_value.p()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, element_protocol_value = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            element_value,
            context,
            max_depth.wrapping_sub(1),
            additional_parameters,
            duplicate_tracker,
            element_protocol_value.p(),
        );
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        serialized_value
            .push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(element_protocol_value.p()));
    }
    result.assign_move::<(), (), ()>(serialized_value.p());
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_array(
    ret: Ptr<DispatchResponse>,
    value: Local<Array>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_ARRAY.p()));
        result.set_string(t, t_2);
    }
    if max_depth > 0 {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        serialize_array_value(
            ret,
            value,
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            serialized_value.p(),
        );
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(serialized_value.p()));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_map(
    ret: Ptr<DispatchResponse>,
    value: Local<Map>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_MAP.p()));
        result.set_string(t, t_2);
    }
    if max_depth > 0 {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = ListValue::create());
        let properties_and_values = value.as_array();
        let length = properties_and_values.length();
        if !duplicate_tracker.take_values(length) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Object is too large to be returned by value".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        serialized_value.reserve((length / 2).min(1024) as usize);
        let isolate = Isolate::get_current();
        let mut i: u32 = 0;
        while i < length {
            {
                let _loop_handles = rt::scoped(HandleScope::new(isolate));
                let mut key_v8_value = Local::<v8_value::Value>::new();
                let mut property_v8_value = Local::<v8_value::Value>::new();
                rt::scoped!(unique_ptr<Value, default_delete<Value>>, key_protocol_value = unique_ptr::<Value, default_delete<Value>>::new());
                rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, property_protocol_value = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
                if !properties_and_values.get_u32(context, i).to_local(key_v8_value.p())
                    || !properties_and_values.get_u32(context, i + 1).to_local(property_v8_value.p())
                {
                    DispatchResponse::server_error(
                        ret,
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"exception during deep serialization".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    );
                    return;
                }
                if key_v8_value.is_string() {
                    let key_string = key_v8_value.as_string();
                    if !duplicate_tracker.take_characters(key_string) {
                        DispatchResponse::server_error(
                            ret,
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"Object is too large to be returned by value".p(),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                        );
                        return;
                    }
                    rt::object!(String16, t = to_protocol_string(isolate, key_string));
                    rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
                    key_protocol_value.assign(t_2.p());
                } else {
                    rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, key_dictionary_protocol_value = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
                    V8DeepSerializer::serialize_v8_value_value(
                        ret,
                        key_v8_value,
                        context,
                        max_depth - 1,
                        additional_parameters,
                        duplicate_tracker,
                        key_dictionary_protocol_value.p(),
                    );
                    let _response = rt::guard(ret);
                    if !ret.is_success() {
                        core::mem::forget(_response);
                        return;
                    }
                    key_protocol_value.assign(key_dictionary_protocol_value.p());
                }
                V8DeepSerializer::serialize_v8_value_value(
                    ret,
                    property_v8_value,
                    context,
                    max_depth - 1,
                    additional_parameters,
                    duplicate_tracker,
                    property_protocol_value.p(),
                );
                let _response = rt::guard(ret);
                if !ret.is_success() {
                    core::mem::forget(_response);
                    return;
                }
                rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, key_value_list = ListValue::create());
                key_value_list.push_value(unique_ptr::new_move(key_protocol_value.p()));
                key_value_list.push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(
                    property_protocol_value.p(),
                ));
                serialized_value
                    .push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(key_value_list.p()));
            }
            i = i.wrapping_add(2);
        }
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(serialized_value.p()));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_set(
    ret: Ptr<DispatchResponse>,
    value: Local<Set>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_SET.p()));
        result.set_string(t, t_2);
    }
    if max_depth > 0 {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        serialize_array_value(
            ret,
            value.as_array(),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            serialized_value.p(),
        );
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(serialized_value.p()));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_object_value(
    ret: Ptr<DispatchResponse>,
    value: Local<Object>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<unique_ptr<ListValue, default_delete<ListValue>>>,
) {
    rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = ListValue::create());
    // Iterate through object's enumerable properties ignoring symbols.
    let mut property_names = Local::<Array>::new();
    if !value
        .get_own_property_names_with_filter(context, ONLY_ENUMERABLE | SKIP_SYMBOLS, KeyConversionMode::ConvertToString)
        .to_local(property_names.p())
    {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"exception during deep serialization".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    let length = property_names.length();
    if !duplicate_tracker.take_values(length) {
        DispatchResponse::server_error(
            ret,
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    c"Object is too large to be returned by value".p(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
        );
        return;
    }
    serialized_value.reserve(length.min(1024) as usize);
    let isolate = Isolate::get_current();
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut key_v8_value = Local::<v8_value::Value>::new();
        let mut property_v8_value = Local::<v8_value::Value>::new();
        rt::scoped!(unique_ptr<Value, default_delete<Value>>, key_protocol_value = unique_ptr::<Value, default_delete<Value>>::new());
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, property_protocol_value = unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::new());
        if !property_names.get_u32(context, i).to_local(key_v8_value.p()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if !key_v8_value.is_string() {
            continue;
        }
        let has_real_named_property =
            value.has_real_named_property(context, Local::from_local(key_v8_value.as_string()));
        if has_real_named_property.is_nothing() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        // Don't access properties with interceptors.
        if !has_real_named_property.from_just() {
            continue;
        }
        let key_string = key_v8_value.as_string();
        if !duplicate_tracker.take_characters(key_string) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Object is too large to be returned by value".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        {
            rt::object!(String16, t = to_protocol_string(isolate, key_string));
            rt::scoped!(unique_ptr<StringValue, default_delete<StringValue>>, t_2 = StringValue::create(t));
            key_protocol_value.assign(t_2.p());
        }
        if !value.get(context, key_v8_value).to_local(property_v8_value.p()) {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            property_v8_value,
            context,
            max_depth.wrapping_sub(1),
            additional_parameters,
            duplicate_tracker,
            property_protocol_value.p(),
        );
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, key_value_list = ListValue::create());
        key_value_list.push_value(unique_ptr::new_move(key_protocol_value.p()));
        key_value_list
            .push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(property_protocol_value.p()));
        serialized_value.push_value(unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(key_value_list.p()));
    }
    result.assign_move::<(), (), ()>(serialized_value.p());
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_object(
    ret: Ptr<DispatchResponse>,
    value: Local<Object>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
    result: Ptr<DictionaryValue>,
) {
    {
        rt::object!(t = String16::construct_from_str(c"type".p()));
        rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_OBJECT.p()));
        result.set_string(t, t_2);
    }
    if max_depth > 0 {
        rt::scoped!(unique_ptr<ListValue, default_delete<ListValue>>, serialized_value = unique_ptr::<ListValue, default_delete<ListValue>>::new());
        serialize_object_value(
            ret,
            value.as__2(),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            serialized_value.p(),
        );
        let _response = rt::guard(ret);
        if !ret.is_success() {
            core::mem::forget(_response);
            return;
        }
        rt::object!(t = String16::construct_from_str(c"value".p()));
        result.set_value(t, unique_ptr::<Value, default_delete<Value>>::from_unique_ptr(serialized_value.p()));
    }
    DispatchResponse::success(ret);
}

impl V8DeepSerializer {
    pub unsafe fn serialize_v8_value(
        ret: Ptr<DispatchResponse>,
        value: Local<Object>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<DictionaryValue>,
    ) {
        if value.is_array() {
            serialize_array(
                ret,
                value.as_array_(),
                context,
                max_depth,
                additional_parameters,
                duplicate_tracker,
                result,
            );
            return;
        }
        if value.is_regexp() {
            serialize_regexp(ret, value.as_regexp(), context, duplicate_tracker, result);
            return;
        }
        if value.is_date() {
            serialize_date(ret, value.as_date(), context, duplicate_tracker, result);
            return;
        }
        if value.is_map() {
            serialize_map(ret, value.as_map(), context, max_depth, additional_parameters, duplicate_tracker, result);
            return;
        }
        if value.is_set() {
            serialize_set(ret, value.as_set(), context, max_depth, additional_parameters, duplicate_tracker, result);
            return;
        }
        if value.is_weak_map() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_WEAKMAP.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_weak_set() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_WEAKSET.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_native_error() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_ERROR.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_proxy() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_PROXY.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_promise() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_PROMISE.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_typed_array() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_TYPEDARRAY.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_array_buffer() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_ARRAYBUFFER.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_function() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_FUNCTION.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_generator_object() {
            {
                rt::object!(t = String16::construct_from_str(c"type".p()));
                rt::object!(t_2 = String16::construct_from_str(*TYPE_ENUM_GENERATOR.p()));
                result.set_string(t, t_2);
            }
            DispatchResponse::success(ret);
            return;
        }
        // Serialize as an Object.
        serialize_object(ret, value.as__2(), context, max_depth, additional_parameters, duplicate_tracker, result);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn serialize_v8_value_value(
        ret: Ptr<DispatchResponse>,
        value: Local<v8_value::Value>,
        context: Local<Context>,
        mut max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: Ptr<V8SerializationDuplicateTracker>,
        result: Ptr<unique_ptr<DictionaryValue, default_delete<DictionaryValue>>>,
    ) {
        if value.is_undefined() {
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_UNDEFINED.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if (*value.arrow()).is_null() {
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_NULL.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_boolean() {
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_BOOLEAN.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                result.set_boolean(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    value.as_boolean().value(),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_number() {
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_NUMBER.p());
                        t_2.live()
                    },
                );
            }
            let number = value.as_number();
            let raw_value = number.value();
            if isnan_f64(raw_value) {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                result.set_value(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                        *t_2.p().m() = StringValue::create_str(c"NaN".p());
                        t_2.live()
                    }),
                );
            } else if raw_value == 0.0 && signbit_f64(raw_value) {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                result.set_value(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                        *t_2.p().m() = StringValue::create_str(c"-0".p());
                        t_2.live()
                    }),
                );
            } else if isinf_f64(raw_value) {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                result.set_value(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                        *t_2.p().m() = StringValue::create_str(if signbit_f64(raw_value) {
                            c"-Infinity".p()
                        } else {
                            c"Infinity".p()
                        });
                        t_2.live()
                    }),
                );
            } else {
                rt::temp!(t, String16);
                rt::temp!(t_2, unique_ptr<FundamentalValue, default_delete<FundamentalValue>>);
                result.set_value(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<FundamentalValue>({
                        *t_2.p().m() = FundamentalValue::create_f64(raw_value);
                        t_2.live()
                    }),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_bigint() {
            let big_int = value.as_bigint();
            let string_value = get_bigint_string_value(Isolate::get_current(), big_int);
            if !duplicate_tracker.take_characters(string_value) {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Object is too large to be returned by value".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_BIGINT.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, unique_ptr<StringValue, default_delete<StringValue>>);
                result.set_value(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<StringValue>({
                        to_protocol_string(t_2.p(), Isolate::get_current(), string_value);
                        *t_3.p().m() = StringValue::create(t_2.live());
                        t_3.live()
                    }),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_string() {
            let string_value = value.as_string();
            if !duplicate_tracker.take_characters(string_value) {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Object is too large to be returned by value".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            result.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(DictionaryValue::create()).0));
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_STRING.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"value".p());
                        t.live()
                    },
                    {
                        to_protocol_string(t_2.p(), Isolate::get_current(), string_value);
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_symbol() {
            let mut is_known = false;
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(duplicate_tracker.link_existing_or_create(value, is_known.p())).0,
            ));
            if !result.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"exception during deep serialization".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            if is_known {
                DispatchResponse::success(ret);
                return;
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    {
                        t_2.p().construct_from_str(*TYPE_ENUM_SYMBOL.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if value.is_object() {
            let object = value.as_();
            max_depth = MAX_PROTOCOL_DEPTH.min(max_depth);
            let mut is_known = false;
            result.assign_move::<(), (), ()>(Ptr::to(
                &mut rt::scoped(
                    duplicate_tracker.link_existing_or_create(Local::from_local_object(object), is_known.p()),
                )
                .0,
            ));
            if !result.to_bool() {
                DispatchResponse::server_error(
                    ret,
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"exception during deep serialization".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                );
                return;
            }
            if is_known {
                DispatchResponse::success(ret);
                return;
            }
            // Check if embedder implemented custom serialization.
            rt::scoped!(unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>, embedder_deep_serialized_result = client_for(context).dyn_deep_serialize(Local::from_local_object(object), max_depth, additional_parameters));
            if embedder_deep_serialized_result.to_bool() {
                if !embedder_deep_serialized_result.is_success {
                    {
                        let mut t = embedder_deep_serialized_result.error_message.string();
                        rt::object!(String16, t_2 = to_string16(t.p()));
                        rt::object!(string, t_3 = t_2.utf8());
                        DispatchResponse::server_error(ret, t_3);
                    }
                    return;
                }
                {
                    rt::temp!(t, String16);
                    let mut t_2 = rt::room!(StringView);
                    rt::temp!(t_3, String16);
                    result.set_string(
                        {
                            t.p().construct_from_str(c"type".p());
                            t.live()
                        },
                        {
                            t_2 = embedder_deep_serialized_result.serialized_value.type_.string();
                            to_string16(t_3.p(), t_2.p());
                            t_3.live()
                        },
                    );
                }
                let mut v8_value = Local::<v8_value::Value>::new();
                if embedder_deep_serialized_result.serialized_value.value.to_local(v8_value.p())
                    && !v8_value.is_undefined()
                {
                    rt::scoped!(unique_ptr<Value, default_delete<Value>>, protocol_value = unique_ptr::<Value, default_delete<Value>>::new());
                    to_protocol_value_context_i32_protocol_value_budget(
                        ret,
                        context,
                        v8_value,
                        MAX_PROTOCOL_DEPTH,
                        duplicate_tracker.budget(),
                        protocol_value.p(),
                    );
                    let _response = rt::guard(ret);
                    if !ret.is_success() {
                        core::mem::forget(_response);
                        return;
                    }
                    rt::temp!(t, String16);
                    result.set_value(
                        {
                            t.p().construct_from_str(c"value".p());
                            t.live()
                        },
                        unique_ptr::new_move(protocol_value.p()),
                    );
                }
                DispatchResponse::success(ret);
                return;
            }
            // No embedder-implemented serialization. Serialize as V8 Object.
            Self::serialize_v8_value(
                ret,
                object,
                context,
                max_depth,
                additional_parameters,
                duplicate_tracker,
                (*result).deref(),
            );
            return;
        }
        // Fallback in case of unexpected type.
        let mut is_known = false;
        result.assign_move::<(), (), ()>(Ptr::to(
            &mut rt::scoped(duplicate_tracker.link_existing_or_create(value, is_known.p())).0,
        ));
        if !result.to_bool() {
            DispatchResponse::server_error(
                ret,
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"exception during deep serialization".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            );
            return;
        }
        if is_known {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            result.set_string(
                {
                    t.p().construct_from_str(c"type".p());
                    t.live()
                },
                {
                    t_2.p().construct_from_str(*TYPE_ENUM_OBJECT.p());
                    t_2.live()
                },
            );
        }
        DispatchResponse::success(ret);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_deep_serializer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
