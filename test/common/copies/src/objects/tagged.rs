// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::objects::tagged::{
    Tagged_ArrayBoilerplateDescription, Tagged_ClosureFeedbackCellArray, Tagged_ContextCell, Tagged_FeedbackCell,
    Tagged_FeedbackMetadata, Tagged_HeapObject, Tagged_ObjectBoilerplateDescription, Tagged_OrderedNameDictionary,
    Tagged_PromiseHole, Tagged_PropertyCellHole, Tagged_StaleRegister, Tagged_UninitializedHole,
    Tagged_Union_JSReceiver_Undefined, Tagged_WasmCapiFunction, Tagged_WasmCapiFunctionData,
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

// Specialized Tagged<T> for read-only references to T, which are known to be
// subclasses of HeapObject in ReadOnlySpace.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_eaed {
    pub base: Tagged_ArrayBoilerplateDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ad52 {
    pub base: Tagged_ClosureFeedbackCellArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_ContextCell {
    pub base: Tagged_ContextCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_FeedbackCell {
    pub base: Tagged_FeedbackCell,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_FeedbackMetadata {
    pub base: Tagged_FeedbackMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ba1b {
    pub base: Tagged_ObjectBoilerplateDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_OrderedNameDictionary {
    pub base: Tagged_OrderedNameDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_PromiseHole {
    pub base: Tagged_PromiseHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_PropertyCellHole {
    pub base: Tagged_PropertyCellHole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_StaleRegister {
    pub base: Tagged_StaleRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_ReadOnly_UninitializedHole {
    pub base: Tagged_UninitializedHole,
}

impl Tagged_eaed {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ArrayBoilerplateDescription::new(ptr) } }
}

impl Tagged_ad52 {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ClosureFeedbackCellArray::new(ptr) } }
}

impl Tagged_ReadOnly_ContextCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ContextCell::new(ptr) } }
}

impl Tagged_ReadOnly_FeedbackCell {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_FeedbackCell::new(ptr) } }
}

impl Tagged_ReadOnly_FeedbackMetadata {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_FeedbackMetadata::new_usize(ptr) } }
}

impl Tagged_ba1b {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_ObjectBoilerplateDescription::new(ptr) } }
}

impl Tagged_ReadOnly_OrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_OrderedNameDictionary::new(ptr) } }
}

impl Tagged_ReadOnly_PromiseHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_PromiseHole::new(ptr) } }
}

impl Tagged_ReadOnly_PropertyCellHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_PropertyCellHole::new(ptr) } }
}

impl Tagged_ReadOnly_StaleRegister {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_StaleRegister::new(ptr) } }
}

impl Tagged_ReadOnly_UninitializedHole {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_UninitializedHole::new(ptr) } }
}
