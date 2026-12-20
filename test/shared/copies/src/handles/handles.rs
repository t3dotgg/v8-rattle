// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::include::v8_handle_base::{StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_JSReceiver, DirectHandle_Object, Handle_Context,
    Handle_HeapObject, Handle_JSArray, Handle_JSFunction, Handle_JSGlobalObject, Handle_JSObject, Handle_JSReceiver,
    Handle_Map, Handle_Object, Handle_TransitionArray,
};
use crate::test_::common::copies::lib::__vector::vector::vector_DirectHandleUnchecked_JSFunction;
use crate::test_::common::copies::src::handles::handles::{DirectHandleUnchecked_JSFunction, DirectHandleVector_JSFunction};

impl Handle_HeapObject {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_Context(handle: Handle_Context) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_JSArray(handle: Handle_JSArray) -> Self { Self { base: handle.base } }
}

impl Handle_Object {
    #[inline(always)]
    pub unsafe fn new_TransitionArray(handle: Handle_TransitionArray) -> Self { Self { base: handle.base } }
}

impl DirectHandle_JSObject {
    #[inline(always)]
    pub unsafe fn new_JSGlobalObject(handle: Handle_JSGlobalObject) -> Self {
        Self { handle_: Handle_JSObject::new_JSGlobalObject(handle) }
    }
}

impl DirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSGlobalObject(handle: Handle_JSGlobalObject) -> Self {
        Self { handle_: Handle_JSReceiver::new_JSGlobalObject(handle) }
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_Map(handle: Handle_Map) -> Self { Self { handle_: Handle_Object::new_Map(handle) } }
}

impl DirectHandle_JSFunction {
    #[inline]
    pub unsafe fn new_no_checking_tag(do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: Handle_JSFunction::new() }
    }
}

impl DirectHandleUnchecked_JSFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: DirectHandle_JSFunction::new_no_checking_tag(StackAllocated_0::do_not_check) }
    }
}

impl DirectHandleVector_JSFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_DirectHandleUnchecked_JSFunction::dtor(&raw mut (*this).backing_); }

    #[inline]
    pub unsafe fn new_Isolate(isolate: *mut Isolate) -> Self {
        Self { backing_: vector_DirectHandleUnchecked_JSFunction::new() }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        vector_DirectHandleUnchecked_JSFunction::size(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, n: usize) -> *mut DirectHandle_JSFunction {
        vector_DirectHandleUnchecked_JSFunction::op_index(&raw mut (*this).backing_, n) as *mut DirectHandle_JSFunction
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, n: usize) {
        vector_DirectHandleUnchecked_JSFunction::resize(&raw mut (*this).backing_, n);
    }
}
