// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/v8-serialization-duplicate-tracker.cc, src/inspector/v8-serialization-duplicate-tracker.h
// What libv8.so has in another form than src/inspector/v8_serialization_duplicate_tracker.rs, or alone.

use super::*;

impl V8SerializationDuplicateTracker {
    /// Returns a `protocol::DictionaryValue` value either empty if the V8 value
    /// was not serialized yet, or filled in as a reference to previousely
    /// serialized protocol value. Returns nullptr if a V8 exception occurs.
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

    /// Records a newly serialized value; returns false if Map::Set fails.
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

    /// Looks up a previously serialized value; returns false if Map::Get fails.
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
}
