// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName};
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBuffer_DetachCallback_Wrapped_Wrapper;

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

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_TestGarbagedCollectedData_buffer: rt::Const<NameBuffer<25, 26>> =
    rt::Const::new(NameBuffer::<25, 26> { name: rt::chars(b"TestGarbagedCollectedData") });

pub static GetTypename_GCedWithCppHeapExternalJSRef_buffer: rt::Const<NameBuffer<28, 29>> =
    rt::Const::new(NameBuffer::<28, 29> { name: rt::chars(b"GCedWithCppHeapExternalJSRef") });

impl NameTrait<GCedWithCppHeapExternalJSRef> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_f41e7(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9b834(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9b834(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithCppHeapExternalJSRef(), name_was_hidden: false }
    }
}

impl NameTrait<TestGarbagedCollectedData> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c5430(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c732d(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_c732d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TestGarbagedCollectedData(), name_was_hidden: false }
    }
}

impl NameTrait<TestArrayBuffer_DetachCallback_Wrapped_Wrapper> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_15af2(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}
