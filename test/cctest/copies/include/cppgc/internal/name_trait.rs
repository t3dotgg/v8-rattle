// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;
use crate::test_::shared::copies::include::cppgc::internal::name_trait::{NameBuffer_25, NameBuffer_28};

pub unsafe fn GetTypename_GCedWithCppHeapExternalJSRef() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithCppHeapExternalJSRef_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_TestGarbagedCollectedData() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TestGarbagedCollectedData_buffer.p()).name as *const i8
}

// NameBuffer is an indirection that is needed to make sure that only a
// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_TestGarbagedCollectedData_buffer: rt::Const<NameBuffer_25> =
    rt::Const::new(NameBuffer_25 { name: rt::chars(b"TestGarbagedCollectedData") });

pub static GetTypename_GCedWithCppHeapExternalJSRef_buffer: rt::Const<NameBuffer_28> =
    rt::Const::new(NameBuffer_28 { name: rt::chars(b"GCedWithCppHeapExternalJSRef") });

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithCppHeapExternalJSRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TestGarbagedCollectedData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Wrapper {
    pub _empty: u8,
}

impl NameTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TestGarbagedCollectedData {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Wrapper {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(
            &raw const (*(obj as *const TestArrayBuffer_DetachCallback_Wrapped_Wrapper)).base.base,
            name_retrieval_mode,
        )
    }

    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_GCedWithCppHeapExternalJSRef {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCppHeapExternalJSRef(), name_was_hidden: false }
    }
}

impl NameTrait_TestGarbagedCollectedData {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TestGarbagedCollectedData(), name_was_hidden: false }
    }
}
