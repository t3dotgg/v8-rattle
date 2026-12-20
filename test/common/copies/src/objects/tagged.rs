// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Union_JSReceiver_Undefined, Tagged_WasmCapiFunction, Tagged_WasmCapiFunctionData,
};
use crate::test_::common::copies::src::objects::managed::{CppGCManaged_FuncData, CppGCManaged_ManagedData};

impl Tagged_Union_JSReceiver_Undefined {
    // Implicit conversion for subclasses.
    #[inline(always)]
    pub unsafe fn new_WasmCapiFunction(other: Tagged_WasmCapiFunction) -> Self {
        Self { base: Tagged_HeapObject::new_usize(other.base.base.ptr()) }
    }
}

// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_FuncData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_ManagedData {
    pub base: Tagged_HeapObject,
}

impl Tagged_WasmCapiFunctionData {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: Tagged_HeapObject::new() } }
}

impl Tagged_CppGCManaged_FuncData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_FuncData { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_ManagedData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_ManagedData { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_FuncData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_ManagedData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_FuncData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_FuncData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_FuncData
    }
}

impl Tagged_CppGCManaged_ManagedData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_ManagedData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_ManagedData
    }
}
