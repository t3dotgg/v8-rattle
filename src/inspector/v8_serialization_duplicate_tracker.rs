// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-serialization-duplicate-tracker.cc, src/inspector/v8-serialization-duplicate-tracker.h

use crate::gen_::src::inspector::protocol::Protocol::DictionaryValue;
use crate::include::v8_container::Map;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Integer, String};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::inspector::string_16::String16;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn take_values(&self, count: u32) -> bool {
        if count > self.values {
            return false;
        }
        self.m().values = self.values.wrapping_sub(count);
        true
    }

    #[inline]
    pub unsafe fn take_characters(&self, string: Local<String>) -> bool {
        let length = string.length() as u32;
        if length > self.characters {
            return false;
        }
        self.m().characters = self.characters.wrapping_sub(length);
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
    pub m_serialized_values: vector<Ptr<DictionaryValue>, allocator<Ptr<DictionaryValue>>>,
}

impl V8SerializationDuplicateTracker {
    #[inline]
    pub unsafe fn destroy(&self) { self.m_serialized_values.destroy(); }

    #[inline]
    pub unsafe fn take_characters(&self, string: Local<String>) -> bool { self.m_budget.take_characters(string) }

    #[inline]
    pub unsafe fn take_values(&self, count: u32) -> bool { self.m_budget.take_values(count) }

    #[inline]
    pub unsafe fn budget(&self) -> Ptr<ProtocolValueBudget> { self.m_budget.p() }
}

impl rt::Destroy for V8SerializationDuplicateTracker {
    #[inline(always)]
    unsafe fn destroy(this: *mut V8SerializationDuplicateTracker) { V8SerializationDuplicateTracker::destroy(&*this) }
}

impl V8SerializationDuplicateTracker {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn link_existing_or_create(
        &self,
        v8_value: Local<Value>,
        is_known: Ptr<bool>,
    ) -> unique_ptr<DictionaryValue, default_delete<DictionaryValue>> {
        // Look up whether this V8 value was already serialized.
        let mut maybe_known_serialized_value: Ptr<DictionaryValue> = Ptr::null();
        // Bail out if the V8 Map lookup failed (e.g. on stack overflow).
        if !self.find_known_serialized_value(v8_value, maybe_known_serialized_value.p()) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        rt::scoped!(unique_ptr<DictionaryValue, default_delete<DictionaryValue>>, result = DictionaryValue::create());
        if maybe_known_serialized_value.is_null() {
            *is_known.m() = false;
            // Keep reference to the serialized value, so that
            // `weakLocalObjectReference` can be set later.
            if !self.set_known_serialized_value(v8_value, result.get()) {
                // Bail out if storing into the V8 Map failed (e.g. on stack overflow).
                return unique_ptr::from_ptrrtcvoid(Ptr::null());
            }
        } else {
            *is_known.m() = true;
            rt::scoped!(String16, type_ = String16::new());
            {
                rt::temp!(t, String16);
                maybe_known_serialized_value.get_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    type_.p(),
                );
            }
            {
                rt::temp!(t, String16);
                result.set_string(
                    {
                        t.p().construct_from_str(c"type".p());
                        t.live()
                    },
                    type_.p(),
                );
            }
            let mut weak_local_object_reference: i32 = 0;
            // If `maybeKnownSerializedValue` has no `weakLocalObjectReference` yet,
            // it's need to be set.
            if {
                rt::temp!(t, String16);
                !maybe_known_serialized_value.get_integer(
                    {
                        t.p().construct_from_str(c"weakLocalObjectReference".p());
                        t.live()
                    },
                    weak_local_object_reference.p(),
                )
            } {
                let v = self.m_counter;
                self.m().m_counter = v.wrapping_add(1);
                weak_local_object_reference = v;
                rt::temp!(t, String16);
                maybe_known_serialized_value.set_integer(
                    {
                        t.p().construct_from_str(c"weakLocalObjectReference".p());
                        t.live()
                    },
                    weak_local_object_reference,
                );
            }
            rt::temp!(t, String16);
            result.set_integer(
                {
                    t.p().construct_from_str(c"weakLocalObjectReference".p());
                    t.live()
                },
                weak_local_object_reference,
            );
        }
        unique_ptr::new_move(result.p())
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_known_serialized_value(
        &self,
        v8_value: Local<Value>,
        serialized_value: Ptr<DictionaryValue>,
    ) -> bool {
        // Don't store the raw `serializedValue` pointer in the (in-sandbox) map,
        // but only its index into `m_serializedValues`.
        let index = self.m_serialized_values.size() as i32;
        if self
            .m_v8_object_to_serialized_dictionary
            .set(self.m_context, v8_value, Local::from_local_integer(Integer::make(Isolate::get_current(), index)))
            .is_empty()
        {
            // Return false when Map::Set fails instead of aborting via to_local_checked.
            return false;
        }
        // Record the serialized dictionary on success.
        self.m_serialized_values.push_back_copy(serialized_value);
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn find_known_serialized_value(
        &self,
        v8_value: Local<Value>,
        result: Ptr<Ptr<DictionaryValue>>,
    ) -> bool {
        let mut known_value = Local::<Value>::new();
        // Abort lookup if Map::Get fails due to an exception or stack overflow.
        if !self.m_v8_object_to_serialized_dictionary.get(self.m_context, v8_value).to_local(known_value.p()) {
            return false;
        }
        // Treat a non-Int32 entry (e.g. undefined when absent) as not found.
        if !known_value.is_int32() {
            *result.m() = Ptr::null();
            return true;
        }
        // The map lives in the sandbox and might have been corrupted, so the index
        // must be treated as untrusted and bounds-checked.
        let index = known_value.as_int32().value();
        if index < 0 || index as usize >= self.m_serialized_values.size() {
            *result.m() = Ptr::null();
            return true;
        }
        *result.m() = *self.m_serialized_values.index_mut(index as usize);
        true
    }

    pub unsafe fn construct(&self, context: Local<Context>) {
        self.m().m_budget = ProtocolValueBudget::new();
        self.m().m_context = context;
        self.m().m_counter = 1;
        self.m().m_v8_object_to_serialized_dictionary = Map::make(Isolate::get_current());
        self.m().m_serialized_values = vector::<Ptr<DictionaryValue>, allocator<Ptr<DictionaryValue>>>::new();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/v8_serialization_duplicate_tracker.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
