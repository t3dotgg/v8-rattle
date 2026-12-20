// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::src::d8::copies::src::objects::tagged::{
    Tagged_CppGCManaged_AsyncHooksWrap, Tagged_CppGCManaged_ModuleEmbedderData, Tagged_CppGCManaged_Worker,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSGlobalProxy, DirectHandle_JSReceiver, DirectHandle_Object, HandleBase, Handle_JSBoundFunction,
    Handle_JSFunction, Handle_JSWrappedFunction, Handle_Object, Handle_bce9,
};
use crate::src::objects::tagged::Tagged_9a5c;

#[inline]
pub unsafe fn UncheckedCast_b2c9(value: Handle_Object) -> Handle_CppGCManaged_ModuleEmbedderData {
    Handle_CppGCManaged_ModuleEmbedderData::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_f4b3(value: Handle_Object) -> Handle_CppGCManaged_AsyncHooksWrap {
    Handle_CppGCManaged_AsyncHooksWrap::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManaged_Worker_Object(value: Handle_Object) -> Handle_CppGCManaged_Worker {
    Handle_CppGCManaged_Worker::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSBoundFunction_aad4(value: Handle_bce9) -> Handle_JSBoundFunction {
    Handle_JSBoundFunction::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSFunction_0c15(value: Handle_bce9) -> Handle_JSFunction {
    Handle_JSFunction::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_5821(value: Handle_Object) -> Handle_bce9 { Handle_bce9::new(value.base.location()) }

#[inline]
pub unsafe fn UncheckedCast_68e5(value: Handle_bce9) -> Handle_JSWrappedFunction {
    Handle_JSWrappedFunction::new_usize_ptr(value.base.location())
}

impl Handle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn new_Tagged_CppGCManaged_ModuleEmbedderData(
        object: Tagged_CppGCManaged_ModuleEmbedderData,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn new_Tagged_CppGCManaged_AsyncHooksWrap(
        object: Tagged_CppGCManaged_AsyncHooksWrap,
        isolate: *mut Isolate,
    ) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn new_Tagged_CppGCManaged_Worker(object: Tagged_CppGCManaged_Worker, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_bce9 {
    #[inline(always)]
    pub unsafe fn new_Tagged_9a5c(object: Tagged_9a5c, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_ModuleEmbedderData(
    object: Tagged_CppGCManaged_ModuleEmbedderData,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_ModuleEmbedderData {
    Handle_CppGCManaged_ModuleEmbedderData::new_Tagged_CppGCManaged_ModuleEmbedderData(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_AsyncHooksWrap(
    object: Tagged_CppGCManaged_AsyncHooksWrap,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_AsyncHooksWrap {
    Handle_CppGCManaged_AsyncHooksWrap::new_Tagged_CppGCManaged_AsyncHooksWrap(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_Worker(
    object: Tagged_CppGCManaged_Worker,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_Worker {
    Handle_CppGCManaged_Worker::new_Tagged_CppGCManaged_Worker(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_5d1e(object: Tagged_9a5c, isolate: *mut Isolate) -> Handle_bce9 {
    Handle_bce9::new_Tagged_9a5c(object, isolate)
}

#[inline]
pub unsafe fn UncheckedCast_10a8(value: DirectHandle_Object) -> DirectHandle_CppGCManaged_ModuleEmbedderData {
    DirectHandle_CppGCManaged_ModuleEmbedderData::new_CppGCManaged_ModuleEmbedderData(UncheckedCast_b2c9(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_ef37(value: DirectHandle_Object) -> DirectHandle_CppGCManaged_AsyncHooksWrap {
    DirectHandle_CppGCManaged_AsyncHooksWrap::new_CppGCManaged_AsyncHooksWrap(UncheckedCast_f4b3(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_CppGCManaged_Worker_Object_DirectHandle_Object(
    value: DirectHandle_Object,
) -> DirectHandle_CppGCManaged_Worker {
    DirectHandle_CppGCManaged_Worker::new_CppGCManaged_Worker(UncheckedCast_CppGCManaged_Worker_Object(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_JSGlobalProxy_JSReceiver(value: DirectHandle_JSReceiver) -> DirectHandle_JSGlobalProxy {
    DirectHandle_JSGlobalProxy::new_JSGlobalProxy(crate::src::handles::handles::UncheckedCast_JSGlobalProxy_JSReceiver(
        value.handle_,
    ))
}

// ----------------------------------------------------------------------------
// A Handle provides a reference to an object that survives relocation by
// the garbage collector.
//
// Handles are only valid within a HandleScope. When a handle is created
// for an object a cell is allocated in the current HandleScope.
//
// Also note that Handles do not provide default equality comparison or hashing
// operators on purpose. Such operators would be misleading, because intended
// semantics is ambiguous between Handle location and object identity. Instead
// use either {is_identical_to} or {location} explicitly.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_ModuleEmbedderData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_AsyncHooksWrap {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_Worker {
    pub base: HandleBase,
}

impl Handle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_bce9 {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_Object {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_ModuleEmbedderData(handle: Handle_CppGCManaged_ModuleEmbedderData) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_CppGCManaged_AsyncHooksWrap(handle: Handle_CppGCManaged_AsyncHooksWrap) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_CppGCManaged_Worker(handle: Handle_CppGCManaged_Worker) -> Self { Self { base: handle.base } }
}

impl Handle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_CppGCManaged_ModuleEmbedderData {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_CppGCManaged_AsyncHooksWrap {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_CppGCManaged_Worker {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_CppGCManaged_ModuleEmbedderData {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_CppGCManaged_ModuleEmbedderData::new(*self.base.location())
    }
}

impl Handle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_CppGCManaged_AsyncHooksWrap {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_CppGCManaged_AsyncHooksWrap::new(*self.base.location())
    }
}

impl Handle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_CppGCManaged_Worker {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_CppGCManaged_Worker::new(*self.base.location())
    }
}

impl Handle_bce9 {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_9a5c {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_9a5c::new(*self.base.location())
    }
}

// ----------------------------------------------------------------------------
// When conservative stack scanning is disabled, DirectHandle is a wrapper
// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
// semantics, DirectHandle be implicitly created from an IndirectHandle, but
// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_CppGCManaged_ModuleEmbedderData {
    pub handle_: Handle_CppGCManaged_ModuleEmbedderData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_CppGCManaged_AsyncHooksWrap {
    pub handle_: Handle_CppGCManaged_AsyncHooksWrap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_CppGCManaged_Worker {
    pub handle_: Handle_CppGCManaged_Worker,
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_ModuleEmbedderData(handle: DirectHandle_CppGCManaged_ModuleEmbedderData) -> Self {
        Self { handle_: Handle_Object::new_CppGCManaged_ModuleEmbedderData(handle.handle_) }
    }
}

impl DirectHandle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_ModuleEmbedderData(handle: Handle_CppGCManaged_ModuleEmbedderData) -> Self {
        Self { handle_: handle }
    }
}

impl DirectHandle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_AsyncHooksWrap(handle: Handle_CppGCManaged_AsyncHooksWrap) -> Self {
        Self { handle_: handle }
    }
}

impl DirectHandle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_Worker(handle: Handle_CppGCManaged_Worker) -> Self { Self { handle_: handle } }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_AsyncHooksWrap(handle: Handle_CppGCManaged_AsyncHooksWrap) -> Self {
        Self { handle_: Handle_Object::new_CppGCManaged_AsyncHooksWrap(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_CppGCManaged_Worker(handle: Handle_CppGCManaged_Worker) -> Self {
        Self { handle_: Handle_Object::new_CppGCManaged_Worker(handle) }
    }
}

impl DirectHandle_CppGCManaged_ModuleEmbedderData {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_CppGCManaged_ModuleEmbedderData { self.handle_ }
}

impl DirectHandle_CppGCManaged_AsyncHooksWrap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_CppGCManaged_AsyncHooksWrap { self.handle_ }
}

impl DirectHandle_CppGCManaged_Worker {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_CppGCManaged_Worker { self.handle_ }
}
