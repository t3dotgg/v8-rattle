// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameTrait};
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};
use rt::{Place as _, Ptr, Text as _};

impl NameTrait<ManagedGlobalWrappable> {
    pub unsafe fn get_name_plain_managed_global_wrappable(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(Ptr::new(p0), HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}

impl NameTrait<ManagedWrappableValue> {
    pub unsafe fn get_name_plain_managed_wrappable_value(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void(Ptr::new(p0), HeapObjectNameForUnnamedObject::from_raw(p1))
    }
}
