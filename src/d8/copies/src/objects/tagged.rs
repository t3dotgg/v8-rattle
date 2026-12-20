// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::d8::copies::src::objects::managed::{
    CppGCManaged_AsyncHooksWrap, CppGCManaged_ModuleEmbedderData, CppGCManaged_Worker,
};
use crate::src::objects::tagged::Tagged_HeapObject;

// Generic Tagged<T> for any T that is a subclass of HeapObject. There are
// separate Tagged<T> specialaizations for T==Smi and T==Object, so we know that
// all other Tagged<T> are definitely pointers and not Smis.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_ModuleEmbedderData {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_AsyncHooksWrap {
    pub base: Tagged_HeapObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tagged_CppGCManaged_Worker {
    pub base: Tagged_HeapObject,
}

impl Tagged_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_ModuleEmbedderData { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_AsyncHooksWrap { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut CppGCManaged_Worker { self.ToRawPtr() }
}

impl Tagged_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn new(ptr: usize) -> Self { Self { base: Tagged_HeapObject::new_usize(ptr) } }
}

impl Tagged_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_ModuleEmbedderData {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_ModuleEmbedderData
    }
}

impl Tagged_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_AsyncHooksWrap {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_AsyncHooksWrap
    }
}

impl Tagged_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn ToRawPtr(self) -> *mut CppGCManaged_Worker {
        // Check whether T is taggable on raw ptr access rather than top-level, to
        // allow forward declarations.
        self.base.base.ptr().wrapping_sub(kHeapObjectTag as usize) as *mut CppGCManaged_Worker
    }
}
