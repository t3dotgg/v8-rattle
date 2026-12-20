// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_internalized_string_heap_object;
use crate::src::objects::name::{Name, is_unique_name_heap_object};
use crate::src::objects::string::{ExternalString, InternalizedString, String};
use crate::src::objects::string_table::StringTable;

impl Factory {
    /// Internalized strings are created in the old generation (data space).
    /// TODO(b/42203211): InternalizeString and internalize_name are templatized so
    /// that passing a Handle<T> is not ambiguous when T is a subtype of String or
    /// Name (it could be implicitly converted both to Handle<String> and to
    /// DirectHandle<String>). Here, T should be a subtype of String, which is
    /// enforced by the second template argument and the similar restriction on
    /// Handle's constructor. When the migration to DirectHandle is complete,
    /// these functions can accept simply a DirectHandle<String> or
    /// DirectHandle<Name>.
    #[inline]
    pub unsafe fn internalize_string_external_string(
        this: *mut Self,
        string: Handle<ExternalString>,
    ) -> Handle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle::from_handle::<ExternalString>(string);
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle_external_string(string),
            ),
            Self::isolate(this),
        ))
    }

    #[inline]
    pub unsafe fn internalize_name_string(this: *mut Self, name: Handle<String>) -> Handle<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_heap_object(name.deref().base) {
            return Handle::from_handle::<String>(name);
        }
        Handle::from_handle::<InternalizedString>(indirect_handle_with_isolate::<InternalizedString>(
            StringTable::lookup_string(
                Isolate::string_table(Self::isolate(this)),
                Self::isolate(this),
                DirectHandle::<String>::from_handle(cast::<Handle<String>, Handle<String>, String, String>(name)),
            ),
            Self::isolate(this),
        ))
    }
}
