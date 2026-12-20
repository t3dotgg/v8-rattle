// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameTrait};
use crate::include::cppgc::name_provider::NameProvider;
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};

impl NameTrait<ManagedGlobalWrappable> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_508ef(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<ManagedWrappableValue> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_5398c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}
