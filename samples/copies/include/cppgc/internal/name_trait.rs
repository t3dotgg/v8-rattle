// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait};
use crate::include::cppgc::name_provider::HIDDEN_NAME;
use crate::samples::cppgc::hello_world::Rope;

pub unsafe fn get_typename() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GET_TYPENAME_BUFFER.p()).name as *const i8
}

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER: rt::Const<NameBuffer<4, 5>> =
    rt::Const::new(NameBuffer::<4, 5> { name: rt::chars(b"Rope") });

impl NameTrait<Rope> {
    #[inline]
    pub unsafe fn get_name_rope(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::get_name_for_void_rope(obj, name_retrieval_mode)
    }

    pub unsafe fn get_name_plain_rope(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_rope(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }

    #[inline]
    pub unsafe fn get_name_for_void_rope(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if matches!(name_retrieval_mode, HeapObjectNameForUnnamedObject::UseHiddenName) {
            return HeapObjectName { value: HIDDEN_NAME.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: get_typename(), name_was_hidden: false }
    }
}
