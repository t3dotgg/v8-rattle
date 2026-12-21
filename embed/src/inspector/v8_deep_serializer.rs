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
            let object_2 = client_for(context);
            rt::scoped!(unique_ptr<DeepSerializationResult, default_delete<DeepSerializationResult>>, embedder_deep_serialized_result = rt::same_bytes(((*object_2.cast::<Ptr<V8InspectorClientVtable>>()).deep_serialize)(object_2.raw(), rt::same_bytes(Local::<v8_value::Value>::from_local_object(object)), max_depth, rt::same_bytes(additional_parameters))));
            if embedder_deep_serialized_result.to_bool() {
                if !embedder_deep_serialized_result.is_success {
                    {
                        let object_3 = embedder_deep_serialized_result.error_message.arrow();
                        let mut t: StringView =
                            rt::same_bytes(((*object_3.cast::<Ptr<StringBufferVtable>>()).string)(object_3.raw()));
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
                            let object_3 = embedder_deep_serialized_result.serialized_value.type_.arrow();
                            t_2 =
                                rt::same_bytes(((*object_3.cast::<Ptr<StringBufferVtable>>()).string)(object_3.raw()));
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
