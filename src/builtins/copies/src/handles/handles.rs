// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::src::handles::handles::{
    DirectHandle_AccessorInfo, DirectHandle_HeapObject, DirectHandle_InterceptorInfo, DirectHandle_SwissNameDictionary,
    DirectHandle_Union_String__Undefined, HandleBase, Handle_AccessorInfo, Handle_HeapObject, Handle_InterceptorInfo,
    Handle_InternalizedString, Handle_SwissNameDictionary, Handle_Symbol, Handle_Union_String__Undefined,
};

impl Handle_AccessorInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_HeapObject {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_InterceptorInfo(handle: Handle_InterceptorInfo) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_SwissNameDictionary(handle: Handle_SwissNameDictionary) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_Symbol(handle: Handle_Symbol) -> Self { Self { base: handle.base } }
}

impl DirectHandle_AccessorInfo {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_AccessorInfo::new() } }
}

impl DirectHandle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_InterceptorInfo(handle: DirectHandle_InterceptorInfo) -> Self {
        Self { handle_: Handle_HeapObject::new_InterceptorInfo(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_SwissNameDictionary(handle: DirectHandle_SwissNameDictionary) -> Self {
        Self { handle_: Handle_HeapObject::new_SwissNameDictionary(handle.handle_) }
    }
}

impl DirectHandle_Union_String__Undefined {
    #[inline(always)]
    pub unsafe fn new_InternalizedString(handle: Handle_InternalizedString) -> Self {
        Self { handle_: Handle_Union_String__Undefined::new_InternalizedString(handle) }
    }
}
