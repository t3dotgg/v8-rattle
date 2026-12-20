// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait};
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use crate::test_::cctest::test_api_array_buffer::TestArrayBufferDetachCallbackWrappedWrapper;

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER_TEST_GARBAGED_COLLECTED_DATA: rt::Const<NameBuffer<25, 26>> =
    rt::Const::new(NameBuffer::<25, 26> { name: rt::chars(b"TestGarbagedCollectedData") });

pub static GET_TYPENAME_BUFFER_G_CED_WITH_CPP_HEAP_EXTERNAL_JS_REF: rt::Const<NameBuffer<28, 29>> =
    rt::Const::new(NameBuffer::<28, 29> { name: rt::chars(b"GCedWithCppHeapExternalJSRef") });

impl NameTrait<GCedWithCppHeapExternalJSRef> {
    pub unsafe fn get_name_plain_g_ced_with_cpp_heap_external_js_ref(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_3(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TestGarbagedCollectedData> {
    pub unsafe fn get_name_plain_test_garbaged_collected_data(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_4(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TestArrayBufferDetachCallbackWrappedWrapper> {
    pub unsafe fn get_name_plain_test_array_buffer_detach_callback_wrapped_wrapper(
        p0: *const rt::c_void,
        p1: u8,
    ) -> HeapObjectName {
        Self::get_name_void(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}
