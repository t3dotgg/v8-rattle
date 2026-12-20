// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::NameProvider_kHiddenName;

// Provides constexpr c-string storage for a name of fixed |Size| characters.
// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_29 {
    pub name: [i8; 30],
}

pub unsafe fn GetTypename_DevToolsSession() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_DevToolsSession_buffer.p()).name as *const i8
}

// NameBuffer is an indirection that is needed to make sure that only a
// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_DevToolsSession_buffer: rt::Const<NameBuffer_29> =
    rt::Const::new(NameBuffer_29 { name: rt::chars(b"v8::internal::DevToolsSession") });

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_DevToolsSession {
    pub _empty: u8,
}

impl NameTrait_DevToolsSession {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_DevToolsSession(), name_was_hidden: false }
    }
}
