// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_vtable};
use crate::test_::benchmarks::cpp::bindings::{ManagedGlobalWrappable, ManagedWrappableValue};

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ManagedGlobalWrappable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ManagedWrappableValue {
    pub _empty: u8,
}

impl NameTrait_ManagedGlobalWrappable {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(&raw const (*(obj as *const ManagedGlobalWrappable)).base.base.base, name_retrieval_mode)
    }
}

impl NameTrait_ManagedWrappableValue {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(&raw const (*(obj as *const ManagedWrappableValue)).base.base.base, name_retrieval_mode)
    }
}

impl NameTrait_ManagedGlobalWrappable {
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

impl NameTrait_ManagedWrappableValue {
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
