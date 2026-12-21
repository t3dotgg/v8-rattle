// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h

use crate::src::handles::handles::{DirectHandle, Handle_2, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_internalized_string_heap_object;
use crate::src::objects::name::{Name, is_unique_name_heap_object};
use crate::src::objects::string::{ExternalString, SeqOneByteString, SeqTwoByteString, String};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn internalize_string_external_string(&self, string: Handle_2<ExternalString>) -> Handle_2<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return Handle_2::from_handle(string);
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), <DirectHandle<String>>::from_handle_external_string(string)),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_name_string(&self, name: Handle_2<String>) -> Handle_2<Name> {
        // T should be a subtype of Name, which is enforced by the second template
        // argument.
        if is_unique_name_heap_object(name.deref().base) {
            return Handle_2::from_handle(name);
        }
        Handle_2::from_handle(indirect_handle_with_isolate(
            self.isolate().string_table().lookup_string(
                self.isolate(),
                DirectHandle::from_handle(cast::<String, String, _, Handle_2<String>>(name)),
            ),
            self.isolate(),
        ))
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle_external_string(
        &self,
        string: DirectHandle<ExternalString>,
    ) -> DirectHandle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return <DirectHandle<String>>::from_direct_handle_external_string(string);
        }
        DirectHandle::from_direct_handle_internalized_string(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), <DirectHandle<String>>::from_direct_handle_external_string(string)),
        )
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle_seq_one_byte_string(
        &self,
        string: DirectHandle<SeqOneByteString>,
    ) -> DirectHandle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return DirectHandle::from_direct_handle_seq_one_byte_string(string);
        }
        DirectHandle::from_direct_handle_internalized_string(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), DirectHandle::from_direct_handle_seq_one_byte_string(string)),
        )
    }

    #[inline]
    pub unsafe fn internalize_string_direct_handle_seq_two_byte_string(
        &self,
        string: DirectHandle<SeqTwoByteString>,
    ) -> DirectHandle<String> {
        // T should be a subtype of String, which is enforced by the second template
        // argument.
        if is_internalized_string_heap_object(string.deref().base) {
            return DirectHandle::from_direct_handle_seq_two_byte_string(string);
        }
        DirectHandle::from_direct_handle_internalized_string(
            self.isolate()
                .string_table()
                .lookup_string(self.isolate(), DirectHandle::from_direct_handle_seq_two_byte_string(string)),
        )
    }
}
