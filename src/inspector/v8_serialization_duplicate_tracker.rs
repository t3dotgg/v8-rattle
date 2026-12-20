// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-serialization-duplicate-tracker.cc, src/inspector/v8-serialization-duplicate-tracker.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::v8_container::Map;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_Int32, Local_Map, Local_String_, Local_Value, MaybeLocal_Value};
use crate::include::v8_primitive::{Int32, Integer, String_};
use crate::include::v8_value::Value;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_DictionaryValue;
use crate::src::copies::lib::__vector::vector::vector_DictionaryValue_ptr;
use crate::src::inspector::string_16::String16;

impl V8SerializationDuplicateTracker {
    pub unsafe fn LinkExistingOrCreate(
        this: *mut Self,
        v8Value: Local_Value,
        isKnown: *mut bool,
    ) -> unique_ptr_DictionaryValue {
        // Look up whether this V8 value was already serialized.
        let mut maybeKnownSerializedValue: *mut DictionaryValue = std::ptr::null_mut::<DictionaryValue>();
        // Bail out if the V8 Map lookup failed (e.g. on stack overflow).
        if !Self::FindKnownSerializedValue(this, v8Value, &raw mut maybeKnownSerializedValue) {
            return unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >());
        }
        let mut result = DictionaryValue::create();
        let _result = rt::guard(&raw mut result);
        if maybeKnownSerializedValue.is_null() {
            *isKnown = false;
            // Keep reference to the serialized value, so that
            // `weakLocalObjectReference` can be set later.
            if !Self::SetKnownSerializedValue(this, v8Value, result.get()) {
                // Bail out if storing into the V8 Map failed (e.g. on stack overflow).
                return unique_ptr_DictionaryValue::new_default_delete_DictionaryValue_0_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                );
            }
        } else {
            *isKnown = true;
            let mut type_ = rt::room!(String16);
            String16::ctor(&raw mut type_);
            let _type = rt::guard(&raw mut type_);
            {
                rt::temp!(t_1, String16);
                DictionaryValue::getString(
                    maybeKnownSerializedValue,
                    {
                        String16::ctor_i8_ptr(t_1.p(), c"type".as_ptr());
                        t_1.live()
                    },
                    &raw mut type_,
                )
            };
            {
                rt::temp!(t_2, String16);
                DictionaryValue::setString(
                    result.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_2.p(), c"type".as_ptr());
                        t_2.live()
                    },
                    &raw const type_,
                );
            }
            let mut weakLocalObjectReference: i32 = 0;
            // If `maybeKnownSerializedValue` has no `weakLocalObjectReference` yet,
            // it's need to be set.
            if {
                rt::temp!(t_3, String16);
                !DictionaryValue::getInteger(
                    maybeKnownSerializedValue,
                    {
                        String16::ctor_i8_ptr(t_3.p(), c"weakLocalObjectReference".as_ptr());
                        t_3.live()
                    },
                    &raw mut weakLocalObjectReference,
                )
            } {
                let v_4 = (*this).m_counter;
                (*this).m_counter = v_4.wrapping_add(1);
                weakLocalObjectReference = v_4;
                {
                    rt::temp!(t_5, String16);
                    DictionaryValue::setInteger(
                        maybeKnownSerializedValue,
                        {
                            String16::ctor_i8_ptr(t_5.p(), c"weakLocalObjectReference".as_ptr());
                            t_5.live()
                        },
                        weakLocalObjectReference,
                    );
                }
            }
            {
                rt::temp!(t_6, String16);
                DictionaryValue::setInteger(
                    result.op_arrow(),
                    {
                        String16::ctor_i8_ptr(t_6.p(), c"weakLocalObjectReference".as_ptr());
                        t_6.live()
                    },
                    weakLocalObjectReference,
                );
            }
        }
        unique_ptr_DictionaryValue::new(&raw mut result)
    }

    pub unsafe fn SetKnownSerializedValue(
        this: *mut Self,
        v8Value: Local_Value,
        serializedValue: *mut DictionaryValue,
    ) -> bool {
        // Don't store the raw `serializedValue` pointer in the (in-sandbox) map,
        // but only its index into `m_serializedValues`.
        let index = vector_DictionaryValue_ptr::size(&raw const (*this).m_serializedValues) as i32;
        if Map::Set(
            Local_Map::op_arrow(&raw const (*this).m_v8ObjectToSerializedDictionary),
            (*this).m_context,
            v8Value,
            Local_Value::new_Integer(Integer::New(Isolate::GetCurrent(), index)),
        )
        .IsEmpty()
        {
            // Return false when Map::Set fails instead of aborting via ToLocalChecked.
            return false;
        }
        // Record the serialized dictionary on success.
        vector_DictionaryValue_ptr::push_back(&raw mut (*this).m_serializedValues, &raw const serializedValue);
        true
    }

    pub unsafe fn FindKnownSerializedValue(
        this: *mut Self,
        v8Value: Local_Value,
        result: *mut *mut DictionaryValue,
    ) -> bool {
        let mut knownValue = Local_Value::new();
        // Abort lookup if Map::Get fails due to an exception or stack overflow.
        if !MaybeLocal_Value::ToLocal_Value(
            &Map::Get(
                Local_Map::op_arrow(&raw const (*this).m_v8ObjectToSerializedDictionary),
                (*this).m_context,
                v8Value,
            ),
            &raw mut knownValue,
        ) {
            return false;
        }
        // Treat a non-Int32 entry (e.g. undefined when absent) as not found.
        if !Value::IsInt32(Local_Value::op_arrow(&raw const knownValue)) {
            *result = std::ptr::null_mut::<DictionaryValue>();
            return true;
        }
        // The map lives in the sandbox and might have been corrupted, so the index
        // must be treated as untrusted and bounds-checked.
        let index = Int32::Value(Local_Int32::op_arrow(&knownValue.As_Int32()));
        if index < 0 || index as usize >= vector_DictionaryValue_ptr::size(&raw const (*this).m_serializedValues) {
            *result = std::ptr::null_mut::<DictionaryValue>();
            return true;
        }
        *result = *vector_DictionaryValue_ptr::op_index(&raw mut (*this).m_serializedValues, index as usize);
        true
    }

    pub unsafe fn ctor(this: *mut Self, context: Local_Context) {
        (*this).m_budget = ProtocolValueBudget::new();
        (*this).m_context = context;
        (*this).m_counter = 1;
        (*this).m_v8ObjectToSerializedDictionary = Map::New(Isolate::GetCurrent());
        (*this).m_serializedValues = vector_DictionaryValue_ptr::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolValueBudget {
    // The remaining number of array elements and object properties.
    pub values: u32,
    // The remaining number of characters in strings and property names. The
    // serialized result has to fit into a single string anyway.
    pub characters: u32,
}

impl ProtocolValueBudget {
    #[inline]
    pub unsafe fn new() -> Self { Self { values: 10_000_000, characters: String_::kMaxLength as u32 } }

    #[inline]
    pub unsafe fn takeValues(this: *mut Self, count: u32) -> bool {
        if count > (*this).values {
            return false;
        }
        (*this).values = (*this).values.wrapping_sub(count);
        true
    }

    #[inline]
    pub unsafe fn takeCharacters(this: *mut Self, string: Local_String_) -> bool {
        let length = String_::Length(Local_String_::op_arrow(&raw const string)) as u32;
        if length > (*this).characters {
            return false;
        }
        (*this).characters = (*this).characters.wrapping_sub(length);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct V8SerializationDuplicateTracker {
    pub m_budget: ProtocolValueBudget,
    pub m_context: Local_Context,
    pub m_counter: i32,
    // Maps v8 value to the index of the corresponding serialized value in
    // `m_serializedValues`. The map lives in sandbox-corruptible memory, so it
    // must never hold raw (out-of-sandbox) pointers. Instead it holds indices
    // that are range-checked on lookup, so that a corrupted or replayed map
    // value can at worst alias another serialized value of the same
    // serialization, but never produce a dangling pointer.
    pub m_v8ObjectToSerializedDictionary: Local_Map,
    // Serialized values registered during this serialization. The values are
    // owned by the resulting protocol tree, which outlives this tracker.
    pub m_serializedValues: vector_DictionaryValue_ptr,
}

impl rt::Destroy for V8SerializationDuplicateTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8SerializationDuplicateTracker) { V8SerializationDuplicateTracker::dtor(this) }
}

impl V8SerializationDuplicateTracker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DictionaryValue_ptr::dtor(&raw mut (*this).m_serializedValues); }

    #[inline]
    pub unsafe fn takeCharacters(this: *mut Self, string: Local_String_) -> bool {
        ProtocolValueBudget::takeCharacters(&raw mut (*this).m_budget, string)
    }

    #[inline]
    pub unsafe fn takeValues(this: *mut Self, count: u32) -> bool {
        ProtocolValueBudget::takeValues(&raw mut (*this).m_budget, count)
    }

    #[inline]
    pub unsafe fn budget(this: *mut Self) -> *mut ProtocolValueBudget { &raw mut (*this).m_budget }
}
