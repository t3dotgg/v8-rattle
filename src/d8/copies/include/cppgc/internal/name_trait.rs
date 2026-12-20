// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::NameProvider_kHiddenName;
use crate::src::d8::d8_console::D8Console;

pub unsafe fn GetTypename_D8Console() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_D8Console_buffer.p()).name as *const i8
}

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_D8Console_buffer: rt::Const<NameBuffer<13, 14>> =
    rt::Const::new(NameBuffer::<13, 14> { name: rt::chars(b"v8::D8Console") });

impl NameTrait<D8Console> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f41b9(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1d0af(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1d0af(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_D8Console(), name_was_hidden: false }
    }
}
