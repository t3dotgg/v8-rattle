// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-deep-serializer.cc, src/inspector/v8-deep-serializer.h
// What libv8.so has in another form than src/inspector/v8_deep_serializer.rs, or alone.

use super::*;
use crate::include::v8_inspector::{StringBufferVtable, V8InspectorClientVtable};

impl V8DeepSerializer {
    pub unsafe fn serialize_v8_value_value(
        ret: *mut DispatchResponse,
        value: Local<v8_value::Value>,
        context: Local<Context>,
        mut max_depth: i32,
        additional_parameters: Local<Object>,
        duplicate_tracker: *mut V8SerializationDuplicateTracker,
        result: *mut unique_ptr<DictionaryValue, default_delete<DictionaryValue>>,
    ) {
        if v8_value::Value::is_undefined(Local::<v8_value::Value>::arrow(&raw const value)) {
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
        if v8_value::Value::is_null(Local::<v8_value::Value>::arrow(&raw const value)) {
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
        if v8_value::Value::is_boolean(Local::<v8_value::Value>::arrow(&raw const value)) {
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
        if v8_value::Value::is_number(Local::<v8_value::Value>::arrow(&raw const value)) {
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
                    rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<
                            unique_ptr<StringValue, default_delete<StringValue>>,
                            StringValue,
                        >({
                            *t_2.p() = StringValue::create_str(c"NaN".as_ptr());
                            t_2.live()
                        }),
                    );
                }
            } else if raw_value == 0.0 && signbit_f64(raw_value) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<
                            unique_ptr<StringValue, default_delete<StringValue>>,
                            StringValue,
                        >({
                            *t_2.p() = StringValue::create_str(c"-0".as_ptr());
                            t_2.live()
                        }),
                    );
                }
            } else if isinf_f64(raw_value) {
                {
                    rt::temp!(t, String16);
                    rt::temp!(t_2, unique_ptr<StringValue, default_delete<StringValue>>);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<
                            unique_ptr<StringValue, default_delete<StringValue>>,
                            StringValue,
                        >({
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
                    rt::temp!(t_2, unique_ptr<FundamentalValue, default_delete<FundamentalValue>>);
                    DictionaryValue::set_value(
                        (*result).arrow(),
                        {
                            String16::construct_from_str(t.p(), c"value".as_ptr());
                            t.live()
                        },
                        unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<
                            unique_ptr<FundamentalValue, default_delete<FundamentalValue>>,
                            FundamentalValue,
                        >({
                            *t_2.p() = FundamentalValue::create_f64(raw_value);
                            t_2.live()
                        }),
                    );
                }
            }
            DispatchResponse::success(ret);
            return;
        }
        if v8_value::Value::is_bigint(Local::<v8_value::Value>::arrow(&raw const value)) {
            let big_int = value.as_bigint();
            let string_value = get_bigint_string_value(Isolate::get_current(), big_int);
            if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, string_value) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
                rt::temp!(t_3, unique_ptr<StringValue, default_delete<StringValue>>);
                DictionaryValue::set_value(
                    (*result).arrow(),
                    {
                        String16::construct_from_str(t.p(), c"value".as_ptr());
                        t.live()
                    },
                    unique_ptr::<Value, default_delete<Value>>::from_unique_ptr::<
                        unique_ptr<StringValue, default_delete<StringValue>>,
                        StringValue,
                    >({
                        to_protocol_string(t_2.p(), Isolate::get_current(), string_value);
                        *t_3.p() = StringValue::create(t_2.live());
                        t_3.live()
                    }),
                );
            }
            DispatchResponse::success(ret);
            return;
        }
        if v8_value::Value::is_string(Local::<v8_value::Value>::arrow(&raw const value)) {
            let string_value = value.as_string();
            if !V8SerializationDuplicateTracker::take_characters(duplicate_tracker, string_value) {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"Object is too large to be returned by value".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(DictionaryValue::create()).0,
            );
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
        if v8_value::Value::is_symbol(Local::<v8_value::Value>::arrow(&raw const value)) {
            let mut is_known = false;
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                    duplicate_tracker,
                    value,
                    &raw mut is_known,
                ))
                .0,
            );
            if !(*result).to_bool() {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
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
        if v8_value::Value::is_object(Local::<v8_value::Value>::arrow(&raw const value)) {
            let object = value.as_();
            max_depth = MAX_PROTOCOL_DEPTH.min(max_depth);
            let mut is_known = false;
            unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
                result,
                &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                    duplicate_tracker,
                    Local::<v8_value::Value>::from_local_object(object),
                    &raw mut is_known,
                ))
                .0,
            );
            if !(*result).to_bool() {
                DispatchResponse::server_error(
                    ret,
                    &mut rt::scoped(string::with_s(
                        c"exception during deep serialization".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                return;
            }
            if is_known {
                DispatchResponse::success(ret);
                return;
            }
            // Check if embedder implemented custom serialization.
            let object_2 = client_for(context);
            rt::scoped!(unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>, embedder_deep_serialized_result = rt::same_bytes(((**(object_2 as *const *const V8InspectorClientVtable)).deep_serialize)(object_2, rt::same_bytes(Local::<v8_value::Value>::from_local_object(object)), max_depth, rt::same_bytes(additional_parameters))));
            if embedder_deep_serialized_result.to_bool() {
                if !(*embedder_deep_serialized_result.arrow()).is_success {
                    {
                        let mut t = rt::room!(StringView);
                        rt::temp!(t_2, String16);
                        rt::temp!(t_3, string);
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
                let mut v8_value = Local::<v8_value::Value>::new();
                if MaybeLocal::<v8_value::Value>::to_local(
                    &raw const (*(*embedder_deep_serialized_result.arrow()).serialized_value.arrow()).value,
                    &raw mut v8_value,
                ) && !v8_value::Value::is_undefined(Local::<v8_value::Value>::arrow(&raw const v8_value))
                {
                    rt::scoped!(unique_ptr<Value, default_delete<Value>>, protocol_value = unique_ptr::<Value, default_delete<Value>>::new());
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
                            unique_ptr::<Value, default_delete<Value>>::new_move(&raw mut protocol_value),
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
        unique_ptr::<DictionaryValue, default_delete<DictionaryValue>>::assign_move::<(), (), ()>(
            result,
            &mut rt::scoped(V8SerializationDuplicateTracker::link_existing_or_create(
                duplicate_tracker,
                value,
                &raw mut is_known,
            ))
            .0,
        );
        if !(*result).to_bool() {
            DispatchResponse::server_error(
                ret,
                &mut rt::scoped(string::with_s(
                    c"exception during deep serialization".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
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
