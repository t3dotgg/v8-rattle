// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-deep-serializer.cc, src/inspector/v8-deep-serializer.h

use crate::gen_::src::inspector::protocol::Protocol::{DictionaryValue, FundamentalValue, ListValue, StringValue};
use crate::gen_::src::inspector::protocol::Runtime::{
    TYPE_ENUM_ARRAY, TYPE_ENUM_ARRAYBUFFER, TYPE_ENUM_BIGINT, TYPE_ENUM_BOOLEAN, TYPE_ENUM_DATE, TYPE_ENUM_ERROR,
    TYPE_ENUM_FUNCTION, TYPE_ENUM_GENERATOR, TYPE_ENUM_MAP, TYPE_ENUM_NULL, TYPE_ENUM_NUMBER, TYPE_ENUM_OBJECT,
    TYPE_ENUM_PROMISE, TYPE_ENUM_PROXY, TYPE_ENUM_REGEXP, TYPE_ENUM_SET, TYPE_ENUM_STRING, TYPE_ENUM_SYMBOL,
    TYPE_ENUM_TYPEDARRAY, TYPE_ENUM_UNDEFINED, TYPE_ENUM_WEAKMAP, TYPE_ENUM_WEAKSET,
};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_date::Date;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_inspector::{
    StringBuffer, StringBufferVtable, StringView, V8InspectorClient, V8InspectorClientVtable,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{KeyConversionMode, ONLY_ENUMERABLE, Object, SKIP_SYMBOLS};
use crate::include::v8_primitive::{Boolean, Name, Number};
use crate::include::v8_regexp::RegExp;
use crate::include::v8_value::Value;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::{
    UniquePtrDeepSerializationResult, UniquePtrDictionaryValue, UniquePtrFundamentalValue, UniquePtrListValue,
    UniquePtrStringValue, UniquePtrValue, allocator, default_delete,
};
use crate::lib::string::basic_string;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8DeepSerializer {
    pub _empty: u8,
}

pub unsafe fn client_for(context: Local<Context>) -> *mut V8InspectorClient {
    V8InspectorImpl::client(get_inspector(Isolate::get_current()) as *mut V8InspectorImpl)
}

pub unsafe fn description_for_date(context: Local<Context>, date: Local<Date>) -> UniquePtrValue {
    let isolate = Isolate::get_current();
    rt::object!(try_catch = TryCatch::construct(isolate));
    let date_iso_string = Date::to_iso_string(Local::<Date>::arrow(&raw const date));
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, UniquePtrStringValue);
        to_protocol_string(t.p(), isolate, date_iso_string);
        *t_2.p() = StringValue::create(t.live());
        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>(t_2.live())
    }
}

pub unsafe fn description_for_regexp_flags(ret: *mut String16, value: Local<RegExp>) {
    rt::object!(result_string_builder = String16Builder::construct());
    let flags = RegExp::get_flags(Local::<RegExp>::arrow(&raw const value));
    if (flags & RegExp::HAS_INDICES) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'd' as i8);
    }
    if (flags & RegExp::GLOBAL) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'g' as i8);
    }
    if (flags & RegExp::IGNORE_CASE) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'i' as i8);
    }
    if (flags & RegExp::LINEAR) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'l' as i8);
    }
    if (flags & RegExp::MULTILINE) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'm' as i8);
    }
    if (flags & RegExp::DOT_ALL) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b's' as i8);
    }
    if (flags & RegExp::UNICODE) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'u' as i8);
    }
    if (flags & RegExp::UNICODE_SETS) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'v' as i8);
    }
    if (flags & RegExp::STICKY) as i32 != 0 {
        String16Builder::append_i8(result_string_builder, b'y' as i8);
    }
    String16Builder::to_string(ret, result_string_builder);
}

pub unsafe fn serialize_regexp(
    ret: *mut DispatchResponse,
    value: Local<RegExp>,
    context: Local<Context>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_REGEXP.p());
            t_2.live()
        });
    }
    rt::scoped!(UniquePtrDictionaryValue, result_value = DictionaryValue::create());
    let source = RegExp::get_source(Local::<RegExp>::arrow(&raw const value));
    if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, source) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        rt::temp!(t_3, UniquePtrStringValue);
        DictionaryValue::set_value(
            result_value.arrow(),
            {
                String16::construct_from_str(t.p(), c"pattern".as_ptr());
                t.live()
            },
            UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                to_protocol_string(t_2.p(), Isolate::get_current(), source);
                *t_3.p() = StringValue::create(t_2.live());
                t_3.live()
            }),
        );
    }
    rt::object!(String16, flags = description_for_regexp_flags(value));
    if !String16::is_empty(flags) {
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, UniquePtrStringValue);
            DictionaryValue::set_value(
                result_value.arrow(),
                {
                    String16::construct_from_str(t.p(), c"flags".as_ptr());
                    t.live()
                },
                UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                    *t_2.p() = StringValue::create(flags);
                    t_2.live()
                }),
            );
        }
    }
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"value".as_ptr());
        DictionaryValue::set_value(
            result,
            t.live(),
            UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(&raw mut result_value),
        );
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_date(
    ret: *mut DispatchResponse,
    value: Local<Date>,
    context: Local<Context>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_DATE.p());
            t_2.live()
        });
    }
    rt::scoped!(UniquePtrValue, date_description = description_for_date(context, value.as__2()));
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), c"value".as_ptr());
        DictionaryValue::set_value(result, t.live(), UniquePtrValue::new_move(&raw mut date_description));
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_array_value(
    ret: *mut DispatchResponse,
    value: Local<Array>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut UniquePtrListValue,
) {
    rt::scoped!(UniquePtrListValue, serialized_value = ListValue::create());
    let length = Array::length(Local::<Array>::arrow(&raw const value));
    if length > MAX_ARRAY_LENGTH {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Array length exceeds maximum limit for deep serialization".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    if !V8SerializationDuplicateTracker::take_values(duplicate_tracker, length) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    ListValue::reserve(serialized_value.arrow(), length.min(1024) as usize);
    let isolate = Isolate::get_current();
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut element_value = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const value) as *mut Object, context, i),
            &raw mut element_value,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        rt::scoped!(UniquePtrDictionaryValue, element_protocol_value = UniquePtrDictionaryValue::new());
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            element_value,
            context,
            max_depth.wrapping_sub(1),
            additional_parameters,
            duplicate_tracker,
            &raw mut element_protocol_value,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        ListValue::push_value(
            serialized_value.arrow(),
            UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(
                &raw mut element_protocol_value,
            ),
        );
    }
    UniquePtrListValue::assign_move::<(), ()>(result, &raw mut serialized_value);
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_array(
    ret: *mut DispatchResponse,
    value: Local<Array>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_ARRAY.p());
            t_2.live()
        });
    }
    if max_depth > 0 {
        rt::scoped!(UniquePtrListValue, serialized_value = UniquePtrListValue::new());
        serialize_array_value(
            ret,
            value,
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            &raw mut serialized_value,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"value".as_ptr());
            DictionaryValue::set_value(
                result,
                t.live(),
                UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut serialized_value),
            );
        }
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_map(
    ret: *mut DispatchResponse,
    value: Local<Map>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_MAP.p());
            t_2.live()
        });
    }
    if max_depth > 0 {
        rt::scoped!(UniquePtrListValue, serialized_value = ListValue::create());
        let properties_and_values = Map::as_array(Local::<Map>::arrow(&raw const value));
        let length = Array::length(Local::<Array>::arrow(&raw const properties_and_values));
        if !V8SerializationDuplicateTracker::take_values(duplicate_tracker, length) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is too large to be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        ListValue::reserve(serialized_value.arrow(), (length / 2).min(1024) as usize);
        let isolate = Isolate::get_current();
        let mut i: u32 = 0;
        while i < length {
            {
                let _loop_handles = rt::scoped(HandleScope::new(isolate));
                let mut key_v8_value = Local::<Value>::new();
                let mut property_v8_value = Local::<Value>::new();
                rt::scoped!(UniquePtrValue, key_protocol_value = UniquePtrValue::new());
                rt::scoped!(UniquePtrDictionaryValue, property_protocol_value = UniquePtrDictionaryValue::new());
                if !MaybeLocal::<Value>::to_local(
                    &Object::get_u32(
                        Local::<Array>::arrow(&raw const properties_and_values) as *mut Object,
                        context,
                        i,
                    ),
                    &raw mut key_v8_value,
                ) || !MaybeLocal::<Value>::to_local(
                    &Object::get_u32(
                        Local::<Array>::arrow(&raw const properties_and_values) as *mut Object,
                        context,
                        i + 1,
                    ),
                    &raw mut property_v8_value,
                ) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"exception during deep serialization".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        DispatchResponse::server_error(ret, t.live());
                    }
                    return;
                }
                if Value::is_string(Local::<Value>::arrow(&raw const key_v8_value)) {
                    let key_string = key_v8_value.as_string();
                    if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, key_string) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Object is too large to be returned by value".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            DispatchResponse::server_error(ret, t.live());
                        }
                        return;
                    }
                    {
                        rt::temp!(t, String16);
                        rt::temp!(t_2, UniquePtrStringValue);
                        to_protocol_string(t.p(), isolate, key_string);
                        *t_2.p() = StringValue::create(t.live());
                        UniquePtrValue::assign::<StringValue, default_delete<StringValue>>(
                            &raw mut key_protocol_value,
                            t_2.live(),
                        );
                    }
                } else {
                    rt::scoped!(
                        UniquePtrDictionaryValue,
                        key_dictionary_protocol_value = UniquePtrDictionaryValue::new()
                    );
                    V8DeepSerializer::serialize_v8_value_value(
                        ret,
                        key_v8_value,
                        context,
                        max_depth - 1,
                        additional_parameters,
                        duplicate_tracker,
                        &raw mut key_dictionary_protocol_value,
                    );
                    let _response = rt::guard(ret);
                    if !DispatchResponse::is_success(ret) {
                        core::mem::forget(_response);
                        return;
                    }
                    UniquePtrValue::assign::<DictionaryValue, default_delete<DictionaryValue>>(
                        &raw mut key_protocol_value,
                        &raw mut key_dictionary_protocol_value,
                    );
                }
                V8DeepSerializer::serialize_v8_value_value(
                    ret,
                    property_v8_value,
                    context,
                    max_depth - 1,
                    additional_parameters,
                    duplicate_tracker,
                    &raw mut property_protocol_value,
                );
                let _response = rt::guard(ret);
                if !DispatchResponse::is_success(ret) {
                    core::mem::forget(_response);
                    return;
                }
                rt::scoped!(UniquePtrListValue, key_value_list = ListValue::create());
                ListValue::push_value(key_value_list.arrow(), UniquePtrValue::new_move(&raw mut key_protocol_value));
                ListValue::push_value(
                    key_value_list.arrow(),
                    UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(
                        &raw mut property_protocol_value,
                    ),
                );
                ListValue::push_value(
                    serialized_value.arrow(),
                    UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut key_value_list),
                );
            }
            i = i.wrapping_add(2);
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"value".as_ptr());
            DictionaryValue::set_value(
                result,
                t.live(),
                UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut serialized_value),
            );
        }
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_set(
    ret: *mut DispatchResponse,
    value: Local<Set>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_SET.p());
            t_2.live()
        });
    }
    if max_depth > 0 {
        rt::scoped!(UniquePtrListValue, serialized_value = UniquePtrListValue::new());
        serialize_array_value(
            ret,
            Set::as_array(Local::<Set>::arrow(&raw const value)),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            &raw mut serialized_value,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"value".as_ptr());
            DictionaryValue::set_value(
                result,
                t.live(),
                UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut serialized_value),
            );
        }
    }
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_object_value(
    ret: *mut DispatchResponse,
    value: Local<Object>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut UniquePtrListValue,
) {
    rt::scoped!(UniquePtrListValue, serialized_value = ListValue::create());
    // Iterate through object's enumerable properties ignoring symbols.
    let mut property_names = Local::<Array>::new();
    if !MaybeLocal::<Array>::to_local(
        &Object::get_own_property_names_with_filter(
            Local::<Object>::arrow(&raw const value),
            context,
            ONLY_ENUMERABLE | SKIP_SYMBOLS,
            KeyConversionMode::ConvertToString,
        ),
        &raw mut property_names,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"exception during deep serialization".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    let length = Array::length(Local::<Array>::arrow(&raw const property_names));
    if !V8SerializationDuplicateTracker::take_values(duplicate_tracker, length) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"Object is too large to be returned by value".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            DispatchResponse::server_error(ret, t.live());
        }
        return;
    }
    ListValue::reserve(serialized_value.arrow(), length.min(1024) as usize);
    let isolate = Isolate::get_current();
    for i in 0..length {
        let _loop_handles = rt::scoped(HandleScope::new(isolate));
        let mut key_v8_value = Local::<Value>::new();
        let mut property_v8_value = Local::<Value>::new();
        rt::scoped!(UniquePtrValue, key_protocol_value = UniquePtrValue::new());
        rt::scoped!(UniquePtrDictionaryValue, property_protocol_value = UniquePtrDictionaryValue::new());
        if !MaybeLocal::<Value>::to_local(
            &Object::get_u32(Local::<Array>::arrow(&raw const property_names) as *mut Object, context, i),
            &raw mut key_v8_value,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if !Value::is_string(Local::<Value>::arrow(&raw const key_v8_value)) {
            continue;
        }
        let has_real_named_property = Object::has_real_named_property(
            Local::<Object>::arrow(&raw const value),
            context,
            Local::<Name>::from_local(key_v8_value.as_string()),
        );
        if has_real_named_property.is_nothing() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        // Don't access properties with interceptors.
        if !Maybe::<bool>::from_just(&raw const has_real_named_property) {
            continue;
        }
        let key_string = key_v8_value.as_string();
        if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, key_string) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Object is too large to be returned by value".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, UniquePtrStringValue);
            to_protocol_string(t.p(), isolate, key_string);
            *t_2.p() = StringValue::create(t.live());
            UniquePtrValue::assign::<StringValue, default_delete<StringValue>>(&raw mut key_protocol_value, t_2.live());
        }
        if !MaybeLocal::<Value>::to_local(
            &Object::get(Local::<Object>::arrow(&raw const value), context, key_v8_value),
            &raw mut property_v8_value,
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        V8DeepSerializer::serialize_v8_value_value(
            ret,
            property_v8_value,
            context,
            max_depth.wrapping_sub(1),
            additional_parameters,
            duplicate_tracker,
            &raw mut property_protocol_value,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        rt::scoped!(UniquePtrListValue, key_value_list = ListValue::create());
        ListValue::push_value(key_value_list.arrow(), UniquePtrValue::new_move(&raw mut key_protocol_value));
        ListValue::push_value(
            key_value_list.arrow(),
            UniquePtrValue::from_unique_ptr::<UniquePtrDictionaryValue, DictionaryValue>(
                &raw mut property_protocol_value,
            ),
        );
        ListValue::push_value(
            serialized_value.arrow(),
            UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut key_value_list),
        );
    }
    UniquePtrListValue::assign_move::<(), ()>(result, &raw mut serialized_value);
    DispatchResponse::success(ret);
}

pub unsafe fn serialize_object(
    ret: *mut DispatchResponse,
    value: Local<Object>,
    context: Local<Context>,
    max_depth: i32,
    additional_parameters: Local<Object>,
    duplicate_tracker: *mut V8SerializationDuplicateTracker,
    result: *mut DictionaryValue,
) {
    {
        rt::temp!(t, String16);
        rt::temp!(t_2, String16);
        String16::construct_from_str(t.p(), c"type".as_ptr());
        DictionaryValue::set_string(result, t.live(), {
            String16::construct_from_str(t_2.p(), *TYPE_ENUM_OBJECT.p());
            t_2.live()
        });
    }
    if max_depth > 0 {
        rt::scoped!(UniquePtrListValue, serialized_value = UniquePtrListValue::new());
        serialize_object_value(
            ret,
            value.as__2(),
            context,
            max_depth,
            additional_parameters,
            duplicate_tracker,
            &raw mut serialized_value,
        );
        let _response = rt::guard(ret);
        if !DispatchResponse::is_success(ret) {
            core::mem::forget(_response);
            return;
        }
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), c"value".as_ptr());
            DictionaryValue::set_value(
                result,
                t.live(),
                UniquePtrValue::from_unique_ptr::<UniquePtrListValue, ListValue>(&raw mut serialized_value),
            );
        }
    }
    DispatchResponse::success(ret);
}

impl V8DeepSerializer {
    pub unsafe fn serialize_v8_value(
        ret: *mut DispatchResponse,
        value: Local<Object>,
        context: Local<Context>,
        max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut DictionaryValue,
    ) {
        if Value::is_array(Local::<Object>::arrow(&raw const value) as *const Value) {
            serialize_array(
                ret,
                value.as_array(),
                context,
                max_depth,
                additional_parameters,
                duplicate_tracker,
                result,
            );
            return;
        }
        if Value::is_regexp(Local::<Object>::arrow(&raw const value) as *const Value) {
            serialize_regexp(ret, value.as_regexp(), context, duplicate_tracker, result);
            return;
        }
        if Value::is_date(Local::<Object>::arrow(&raw const value) as *const Value) {
            serialize_date(ret, value.as_date(), context, duplicate_tracker, result);
            return;
        }
        if Value::is_map(Local::<Object>::arrow(&raw const value) as *const Value) {
            serialize_map(ret, value.as_map(), context, max_depth, additional_parameters, duplicate_tracker, result);
            return;
        }
        if Value::is_set(Local::<Object>::arrow(&raw const value) as *const Value) {
            serialize_set(ret, value.as_set(), context, max_depth, additional_parameters, duplicate_tracker, result);
            return;
        }
        if Value::is_weak_map(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_WEAKMAP.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_weak_set(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_WEAKSET.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_native_error(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_ERROR.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_proxy(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_PROXY.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_promise(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_PROMISE.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_typed_array(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_TYPEDARRAY.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_array_buffer(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_ARRAYBUFFER.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_function(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_FUNCTION.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_generator_object(Local::<Object>::arrow(&raw const value) as *const Value) {
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                String16::construct_from_str(t.p(), c"type".as_ptr());
                DictionaryValue::set_string(result, t.live(), {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_GENERATOR.p());
                    t_2.live()
                });
            }
            DispatchResponse::success(ret);
            return;
        }
        // Serialize as an Object.
        serialize_object(ret, value.as__2(), context, max_depth, additional_parameters, duplicate_tracker, result);
    }

    pub unsafe fn serialize_v8_value_value(
        ret: *mut DispatchResponse,
        value: Local<Value>,
        context: Local<Context>,
        mut max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut UniquePtrDictionaryValue,
    ) {
        if Value::is_undefined(Local::<Value>::arrow(&raw const value)) {
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_UNDEFINED.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_null(Local::<Value>::arrow(&raw const value)) {
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_NULL.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_boolean(Local::<Value>::arrow(&raw const value)) {
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_BOOLEAN.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                DictionaryValue::set_boolean(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"value".as_ptr());
                        t.live()
                    },
                    Boolean::value(Local::<Boolean>::arrow(&value.as_boolean())),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_number(Local::<Value>::arrow(&raw const value)) {
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_NUMBER.p());
                        t_2.live()
                    },
                );
            }
            let number = value.as_number();
            let raw_value = Number::value(Local::<Number>::arrow(&raw const number));
            if isnan_f64(raw_value) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, UniquePtrStringValue);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                            *t_2.p() = StringValue::create_str(c"NaN".as_ptr());
                            t_2.live()
                        }),
                    );
                }
            } else if raw_value == 0.0 && signbit_f64(raw_value) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, UniquePtrStringValue);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                            *t_2.p() = StringValue::create_str(c"-0".as_ptr());
                            t_2.live()
                        }),
                    );
                }
            } else if isinf_f64(raw_value) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, UniquePtrStringValue);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                            *t_2.p() = StringValue::create_str(if signbit_f64(raw_value) {
                                c"-Infinity".as_ptr()
                            } else {
                                c"Infinity".as_ptr()
                            });
                            t_2.live()
                        }),
                    );
                }
            } else {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, UniquePtrFundamentalValue);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        UniquePtrValue::from_unique_ptr::<UniquePtrFundamentalValue, FundamentalValue>({
                            *t_2.p() = FundamentalValue::create_f64(raw_value);
                            t_2.live()
                        }),
                    );
                }
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_bigint(Local::<Value>::arrow(&raw const value)) {
            let big_int = value.as_bigint();
            let string_value = get_bigint_string_value(Isolate::get_current(), big_int);
            if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, string_value) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_BIGINT.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                rt::temp!(t_3, UniquePtrStringValue);
                DictionaryValue::set_value(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"value".as_ptr());
                        t.live()
                    },
                    UniquePtrValue::from_unique_ptr::<UniquePtrStringValue, StringValue>({
                        to_protocol_string(t_2.p(), Isolate::get_current(), string_value);
                        *t_3.p() = StringValue::create(t_2.live());
                        t_3.live()
                    }),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_string(Local::<Value>::arrow(&raw const value)) {
            let string_value = value.as_string();
            if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, string_value) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            UniquePtrDictionaryValue::assign_move::<(), ()>(result, &mut rt::scoped(DictionaryValue::create()).0);
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_STRING.p());
                        t_2.live()
                    },
                );
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"value".as_ptr());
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
        if Value::is_symbol(Local::<Value>::arrow(&raw const value)) {
            let mut is_known = false;
            UniquePtrDictionaryValue::assign_move::<(), ()>(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                    duplicate_tracker,
                    value,
                    &raw mut is_known,
                ))
                .0,
            );
            if !(*result).to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            if is_known {
                DispatchResponse::success(ret);
                return;
            }
            {
                rt::temp!(t, String16);
                rt::temp!(t_2, String16);
                DictionaryValue::set_string(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    {
                        String16::construct_from_str(t_2.p(), *TYPE_ENUM_SYMBOL.p());
                        t_2.live()
                    },
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if Value::is_object(Local::<Value>::arrow(&raw const value)) {
            let object = value.as_();
            max_depth = MAX_PROTOCOL_DEPTH.min(max_depth);
            let mut is_known = false;
            UniquePtrDictionaryValue::assign_move::<(), ()>(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                    duplicate_tracker,
                    Local::<Value>::from_local_object(object),
                    &raw mut is_known,
                ))
                .0,
            );
            if !(*result).to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    DispatchResponse::server_error(ret, t.live());
                }
                return;
            }
            if is_known {
                DispatchResponse::success(ret);
                return;
            }
            // Check if embedder implemented custom serialization.
            let object_2 = client_for(context);
            rt::scoped!(
                UniquePtrDeepSerializationResult,
                embedder_deep_serialized_result = ((**(object_2 as *const *const V8InspectorClientVtable))
                    .deep_serialize)(
                    object_2,
                    rt::same_bytes(Local::<Value>::from_local_object(object)),
                    max_depth,
                    rt::same_bytes(additional_parameters)
                )
            );
            if embedder_deep_serialized_result.to_bool() {
                if !(*embedder_deep_serialized_result.arrow()).is_success {
                    {
                        let mut t = rt::room!(StringView);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, basic_string<i8>);
                        String16::utf8(t_3.p(), {
                            to_string16(t_2.p(), {
                                let object_3 = (*embedder_deep_serialized_result.arrow()).error_message.arrow()
                                    as *const StringBuffer;
                                t = ((**(object_3 as *const *const StringBufferVtable)).string)(object_3);
                                &raw const t
                            });
                            t_2.live()
                        });
                        DispatchResponse::server_error(ret, t_3.live());
                    }
                    return;
                }
                {
                    rt::temp!(t, String16);
                    let mut t_2 = rt::room!(StringView);
                    rt::temp!(t_3, String16);
                    DictionaryValue::set_string(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"type".as_ptr());
                            t.live()
                        },
                        {
                            to_string16(t_3.p(), {
                                let object_3 = (*(*embedder_deep_serialized_result.arrow()).serialized_value.arrow())
                                    .type_
                                    .arrow() as *const StringBuffer;
                                t_2 = ((**(object_3 as *const *const StringBufferVtable)).string)(object_3);
                                &raw const t_2
                            });
                            t_3.live()
                        },
                    );
                }
                let mut v8_value = Local::<Value>::new();
                if MaybeLocal::<Value>::to_local(
                    &raw const (*(*embedder_deep_serialized_result.arrow()).serialized_value.arrow()).value,
                    &raw mut v8_value,
                ) && !Value::is_undefined(Local::<Value>::arrow(&raw const v8_value))
                {
                    rt::scoped!(UniquePtrValue, protocol_value = UniquePtrValue::new());
                    to_protocol_value_context_i32_protocol_value_budget(
                        ret,
                        context,
                        v8_value,
                        MAX_PROTOCOL_DEPTH,
                        V8SerializationDuplicateTracker::budget(duplicate_tracker),
                        &raw mut protocol_value,
                    );
                    let _response = rt::guard(ret);
                    if !DispatchResponse::is_success(ret) {
                        core::mem::forget(_response);
                        return;
                    }
                    {
                        rt::temp!(t, String16);
                        DictionaryValue::set_value(
                            (*result).arrow(),
                            {
                                String16::construct_from_str(t.p(), c"value".as_ptr());
                                t.live()
                            },
                            UniquePtrValue::new_move(&raw mut protocol_value),
                        );
                    }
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
        UniquePtrDictionaryValue::assign_move::<(), ()>(
            result,
            &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                duplicate_tracker,
                value,
                &raw mut is_known,
            ))
            .0,
        );
        if !(*result).to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                DispatchResponse::server_error(ret, t.live());
            }
            return;
        }
        if is_known {
            DispatchResponse::success(ret);
            return;
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, String16);
            DictionaryValue::set_string(
                (*result).arrow(),
                {
                    String16::construct_from_str(t.p(), c"type".as_ptr());
                    t.live()
                },
                {
                    String16::construct_from_str(t_2.p(), *TYPE_ENUM_OBJECT.p());
                    t_2.live()
                },
            );
        }
        DispatchResponse::success(ret);
    }
}
