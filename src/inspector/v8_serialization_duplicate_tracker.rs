// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-serialization-duplicate-tracker.cc, src/inspector/v8-serialization-duplicate-tracker.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::v8_container::Map;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{Int32, Integer, String};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::inspector::string_16::String16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolValueBudget {
    /// The remaining number of array elements and object properties.
    pub values: u32,
    /// The remaining number of characters in strings and property names. The
    /// serialized result has to fit into a single string anyway.
    pub characters: u32,
}

impl ProtocolValueBudget {
    #[inline]
    pub unsafe fn new() -> Self { Self { values: 10_000_000, characters: String::MAX_LENGTH as u32 } }

    #[inline]
    pub unsafe fn take_values(this: *mut Self, count: u32) -> bool {
        if count > (*this).values {
            return false;
        }
        (*this).values = (*this).values.wrapping_sub(count);
        true
    }

    #[inline]
    pub unsafe fn take_characters(this: *mut Self, string: Local<String>) -> bool {
        let length = String::length(Local::<String>::arrow(&raw const string)) as u32;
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
    pub m_context: Local<Context>,
    pub m_counter: i32,
    /// Maps v8 value to the index of the corresponding serialized value in
    /// `m_serializedValues`. The map lives in sandbox-corruptible memory, so it
    /// must never hold raw (out-of-sandbox) pointers. Instead it holds indices
    /// that are range-checked on lookup, so that a corrupted or replayed map
    /// value can at worst alias another serialized value of the same
    /// serialization, but never produce a dangling pointer.
    pub m_v8_object_to_serialized_dictionary: Local<Map>,
    /// Serialized values registered during this serialization. The values are
    /// owned by the resulting protocol tree, which outlives this tracker.
    pub m_serialized_values: vector<*mut DictionaryValue, allocator<*mut DictionaryValue>>,
}

impl V8SerializationDuplicateTracker {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::destroy(&raw mut (*this).m_serialized_values);
    }

    #[inline]
    pub unsafe fn take_characters(this: *mut Self, string: Local<String>) -> bool {
        ProtocolValueBudget::take_characters(&raw mut (*this).m_budget, string)
    }

    #[inline]
    pub unsafe fn take_values(this: *mut Self, count: u32) -> bool {
        ProtocolValueBudget::take_values(&raw mut (*this).m_budget, count)
    }

    #[inline]
    pub unsafe fn budget(this: *mut Self) -> *mut ProtocolValueBudget { &raw mut (*this).m_budget }
}

impl rt::Destroy for V8SerializationDuplicateTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8SerializationDuplicateTracker) { V8SerializationDuplicateTracker::destroy(this) }
}

impl V8SerializationDuplicateTracker {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn link_existing_or_create(
        this: *mut Self,
        v8_value: Local<Value>,
        is_known: *mut bool,
    ) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        // Look up whether this V8 value was already serialized.
        let mut maybe_known_serialized_value: *mut DictionaryValue = std::ptr::null_mut::<DictionaryValue>();
        // Bail out if the V8 Map lookup failed (e.g. on stack overflow).
        if !Self::find_known_serialized_value(this, v8_value, &raw mut maybe_known_serialized_value) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, result = DictionaryValue::create());
        if maybe_known_serialized_value.is_null() {
            *is_known = false;
            // Keep reference to the serialized value, so that
            // `weakLocalObjectReference` can be set later.
            if !Self::set_known_serialized_value(this, v8_value, result.get()) {
                // Bail out if storing into the V8 Map failed (e.g. on stack overflow).
                return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
            }
        } else {
            *is_known = true;
            rt::scoped!(String16, type_ = String16::new());
            {
                rt::temp!(t, String16);
                DictionaryValue::get_string(
                    maybe_known_serialized_value,
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    &raw mut type_,
                );
            }
            {
                rt::temp!(t, String16);
                DictionaryValue::set_string(
                    result.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"type".as_ptr());
                        t.live()
                    },
                    &raw const type_,
                );
            }
            let mut weak_local_object_reference: i32 = 0;
            // If `maybeKnownSerializedValue` has no `weakLocalObjectReference` yet,
            // it's need to be set.
            if {
                rt::temp!(t, String16);
                !DictionaryValue::get_integer(
                    maybe_known_serialized_value,
                    {
                        String16::construct_from_str(t.p(), c"weakLocalObjectReference".as_ptr());
                        t.live()
                    },
                    &raw mut weak_local_object_reference,
                )
            } {
                let v = (*this).m_counter;
                (*this).m_counter = v.wrapping_add(1);
                weak_local_object_reference = v;
                {
                    rt::temp!(t, String16);
                    DictionaryValue::set_integer(
                        maybe_known_serialized_value,
                        {
                            String16::construct_from_str(t.p(), c"weakLocalObjectReference".as_ptr());
                            t.live()
                        },
                        weak_local_object_reference,
                    );
                }
            }
            {
                rt::temp!(t, String16);
                DictionaryValue::set_integer(
                    result.arrow(),
                    {
                        String16::construct_from_str(t.p(), c"weakLocalObjectReference".as_ptr());
                        t.live()
                    },
                    weak_local_object_reference,
                );
            }
        }
        unique_ptr::new_move(&raw mut result)
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_known_serialized_value(
        this: *mut Self,
        v8_value: Local<Value>,
        serialized_value: *mut DictionaryValue,
    ) -> bool {
        // Don't store the raw `serializedValue` pointer in the (in-sandbox) map,
        // but only its index into `m_serializedValues`.
        let index = vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::size(
            &raw const (*this).m_serialized_values,
        ) as i32;
        if Map::set(
            Local::<Map>::arrow(&raw const (*this).m_v8_object_to_serialized_dictionary),
            (*this).m_context,
            v8_value,
            Local::<Value>::from_local_integer(Integer::make(Isolate::get_current(), index)),
        )
        .is_empty()
        {
            // Return false when Map::Set fails instead of aborting via to_local_checked.
            return false;
        }
        // Record the serialized dictionary on success.
        vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::push_back_copy(
            &raw mut (*this).m_serialized_values,
            serialized_value,
        );
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn find_known_serialized_value(
        this: *mut Self,
        v8_value: Local<Value>,
        result: *mut *mut DictionaryValue,
    ) -> bool {
        let mut known_value = Local::<Value>::new();
        // Abort lookup if Map::Get fails due to an exception or stack overflow.
        if !MaybeLocal::<Value>::to_local(
            &Map::get(
                Local::<Map>::arrow(&raw const (*this).m_v8_object_to_serialized_dictionary),
                (*this).m_context,
                v8_value,
            ),
            &raw mut known_value,
        ) {
            return false;
        }
        // Treat a non-Int32 entry (e.g. undefined when absent) as not found.
        if !Value::is_int32(Local::<Value>::arrow(&raw const known_value)) {
            *result = std::ptr::null_mut::<DictionaryValue>();
            return true;
        }
        // The map lives in the sandbox and might have been corrupted, so the index
        // must be treated as untrusted and bounds-checked.
        let index = Int32::value(Local::<Int32>::arrow(&known_value.as_int32()));
        if index < 0
            || index as usize
                >= vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::size(
                    &raw const (*this).m_serialized_values,
                )
        {
            *result = std::ptr::null_mut::<DictionaryValue>();
            return true;
        }
        *result = *vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::index_mut(
            &raw mut (*this).m_serialized_values,
            index as usize,
        );
        true
    }

    pub unsafe fn construct(this: *mut Self, context: Local<Context>) {
        (*this).m_budget = ProtocolValueBudget::new();
        (*this).m_context = context;
        (*this).m_counter = 1;
        (*this).m_v8_object_to_serialized_dictionary = Map::make(Isolate::get_current());
        (*this).m_serialized_values = vector::<*mut DictionaryValue, allocator<*mut DictionaryValue>>::new();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_serialization_duplicate_tracker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
