// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::src::copies::lib::__vector::vector::vector_DirectHandleUnchecked_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandleUnchecked_Object, DirectHandleVector_Object, DirectHandle_CppGCManagedBase, DirectHandle_JSFunction,
    DirectHandle_JSReceiver, DirectHandle_Object, DirectHandle_ProtectedFixedArray, DirectHandle_TrustedObject,
    DirectHandle_TrustedPodArray_WireBytesRef, DirectHandle_WasmCapiFunction, DirectHandle_WasmExportedFunction,
    DirectHandle_WasmInstanceObject, HandleBase, Handle_CppGCManagedBase, Handle_HeapObject, Handle_JSAny,
    Handle_JSFunction, Handle_JSReceiver, Handle_JSWeakMap, Handle_Null, Handle_Object, Handle_ProtectedFixedArray,
    Handle_TrustedObject, Handle_TrustedPodArray_WireBytesRef, Handle_WasmCapiFunction, Handle_WasmExportedFunction,
    Handle_WasmGlobalObject, Handle_WasmInstanceObject, Handle_WasmModuleObject, Handle_WasmNull,
    Handle_WasmTableObject,
};
use crate::src::objects::tagged::{
    Tagged_JSWeakMap, Tagged_Object, Tagged_ProtectedFixedArray, Tagged_TrustedPodArray_WireBytesRef,
    Tagged_WasmCapiFunction, Tagged_WasmExportedFunction,
};
use crate::test_::common::copies::lib::__vector::vector::vector_DirectHandleUnchecked_JSFunction;
use crate::test_::common::copies::src::objects::tagged::{Tagged_CppGCManaged_FuncData, Tagged_CppGCManaged_ManagedData};

#[inline]
pub unsafe fn Is_String__Object(value: Handle_Object) -> bool {
    crate::src::objects::casting::Is_String__Object(value.op_deref())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_Null(value: Handle_Null) -> Handle_HeapObject {
    Handle_HeapObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_HeapObject_WasmNull(value: Handle_WasmNull) -> Handle_HeapObject {
    Handle_HeapObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSWeakMap_Object(value: Handle_Object) -> Handle_JSWeakMap {
    Handle_JSWeakMap::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunction_Object(value: Handle_Object) -> Handle_WasmExportedFunction {
    Handle_WasmExportedFunction::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunction_JSAny(value: Handle_JSAny) -> Handle_WasmExportedFunction {
    Handle_WasmExportedFunction::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmExternalFunction_Object(value: Handle_Object) -> Handle_WasmExternalFunction {
    Handle_WasmExternalFunction::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmGlobalObject_JSReceiver(value: Handle_JSReceiver) -> Handle_WasmGlobalObject {
    Handle_WasmGlobalObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmInstanceObject_JSReceiver(value: Handle_JSReceiver) -> Handle_WasmInstanceObject {
    Handle_WasmInstanceObject::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_WasmTableObject_JSReceiver(value: Handle_JSReceiver) -> Handle_WasmTableObject {
    Handle_WasmTableObject::new_usize_ptr(value.base.location())
}

impl Handle_CppGCManaged_FuncData {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_CppGCManaged_FuncData, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

impl Handle_CppGCManaged_ManagedData {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_CppGCManaged_ManagedData, isolate: *mut Isolate) -> Self {
        Self { base: HandleBase::new_usize_Isolate_ptr(object.base.base.ptr(), isolate) }
    }
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_FuncData(
    object: Tagged_CppGCManaged_FuncData,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_FuncData {
    Handle_CppGCManaged_FuncData::new(object, isolate)
}

#[inline(always)]
pub unsafe fn handle_CppGCManaged_ManagedData(
    object: Tagged_CppGCManaged_ManagedData,
    isolate: *mut Isolate,
) -> Handle_CppGCManaged_ManagedData {
    Handle_CppGCManaged_ManagedData::new(object, isolate)
}

#[inline]
pub unsafe fn UncheckedCast_WasmExportedFunction_Object_DirectHandle_Object(
    value: DirectHandle_Object,
) -> DirectHandle_WasmExportedFunction {
    DirectHandle_WasmExportedFunction::new_WasmExportedFunction(UncheckedCast_WasmExportedFunction_Object(
        value.handle_,
    ))
}

#[inline]
pub unsafe fn UncheckedCast_WasmExternalFunction_Object_DirectHandle_Object(
    value: DirectHandle_Object,
) -> DirectHandle_WasmExternalFunction {
    DirectHandle_WasmExternalFunction::new_WasmExternalFunction(UncheckedCast_WasmExternalFunction_Object(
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
pub struct Handle_CppGCManaged_FuncData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_CppGCManaged_ManagedData {
    pub base: HandleBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Handle_WasmExternalFunction {
    pub base: HandleBase,
}

impl Handle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }
}

impl Handle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn new_usize_ptr(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_WasmExternalFunction {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_CppGCManagedBase {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_FuncData(handle: Handle_CppGCManaged_FuncData) -> Self { Self { base: handle.base } }
}

impl Handle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_WasmCapiFunction(handle: Handle_WasmCapiFunction) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmExternalFunction(handle: Handle_WasmExternalFunction) -> Self { Self { base: handle.base } }
}

impl Handle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_WasmGlobalObject(handle: Handle_WasmGlobalObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmInstanceObject(handle: Handle_WasmInstanceObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmModuleObject(handle: Handle_WasmModuleObject) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn new_WasmTableObject(handle: Handle_WasmTableObject) -> Self { Self { base: handle.base } }
}

impl Handle_Object {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_ManagedData(handle: Handle_CppGCManaged_ManagedData) -> Self {
        Self { base: handle.base }
    }

    #[inline(always)]
    pub unsafe fn new_WasmExportedFunction(handle: Handle_WasmExportedFunction) -> Self { Self { base: handle.base } }
}

impl Handle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_JSWeakMap {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_TrustedPodArray_WireBytesRef {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_TrustedPodArray_WireBytesRef {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Tagged_WasmExportedFunction {
        // For non-HeapObjects, there's no on-heap object to dereference, so
        // disallow using operator->.
        //
        // If you got an error here and want to access the Tagged<T>, use
        // operator* -- e.g. for `Tagged<Smi>::value()`, use `(*handle).value()`.
        self.op_deref()
    }
}

impl Handle_JSWeakMap {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_JSWeakMap {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_JSWeakMap::new(*self.base.location())
    }
}

impl Handle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_WasmExportedFunction {
        // This static type check also fails for forward class declarations. We
        // check on access instead of on construction to allow Handles to forward
        // declared types.
        Tagged_WasmExportedFunction::new(*self.base.location())
    }

    // Consider declaring values that contain empty handles as
    // MaybeHandle to force validation before being used as handles.
    #[inline]
    pub unsafe fn null() -> Self { Self::new() }
}

// ----------------------------------------------------------------------------
// When conservative stack scanning is disabled, DirectHandle is a wrapper
// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
// semantics, DirectHandle be implicitly created from an IndirectHandle, but
// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_CppGCManaged_FuncData {
    pub handle_: Handle_CppGCManaged_FuncData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_WasmExternalFunction {
    pub handle_: Handle_WasmExternalFunction,
}

impl DirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn null() -> Self { Self::new_WasmExportedFunction(Handle_WasmExportedFunction::null()) }
}

impl DirectHandle_TrustedObject {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_TrustedObject::new() } }
}

impl DirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: Handle_WasmExportedFunction::new() } }
}

impl DirectHandle_ProtectedFixedArray {
    #[inline(always)]
    pub unsafe fn new(object: Tagged_ProtectedFixedArray, isolate: *mut Isolate) -> Self {
        Self { handle_: Handle_ProtectedFixedArray::new_Tagged_ProtectedFixedArray_Isolate_ptr(object, isolate) }
    }
}

impl DirectHandle_CppGCManagedBase {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_FuncData(handle: DirectHandle_CppGCManaged_FuncData) -> Self {
        Self { handle_: Handle_CppGCManagedBase::new_CppGCManaged_FuncData(handle.handle_) }
    }
}

impl DirectHandle_JSFunction {
    #[inline(always)]
    pub unsafe fn new_WasmCapiFunction(handle: DirectHandle_WasmCapiFunction) -> Self {
        Self { handle_: Handle_JSFunction::new_WasmCapiFunction(handle.handle_) }
    }

    #[inline(always)]
    pub unsafe fn new_WasmExternalFunction(handle: DirectHandle_WasmExternalFunction) -> Self {
        Self { handle_: Handle_JSFunction::new_WasmExternalFunction(handle.handle_) }
    }
}

impl DirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_WasmInstanceObject(handle: DirectHandle_WasmInstanceObject) -> Self {
        Self { handle_: Handle_JSReceiver::new_WasmInstanceObject(handle.handle_) }
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_WasmExportedFunction(handle: DirectHandle_WasmExportedFunction) -> Self {
        Self { handle_: Handle_Object::new_WasmExportedFunction(handle.handle_) }
    }
}

impl DirectHandle_CppGCManaged_FuncData {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_FuncData(handle: Handle_CppGCManaged_FuncData) -> Self { Self { handle_: handle } }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_CppGCManaged_ManagedData(handle: Handle_CppGCManaged_ManagedData) -> Self {
        Self { handle_: Handle_Object::new_CppGCManaged_ManagedData(handle) }
    }
}

impl DirectHandle_WasmExternalFunction {
    #[inline(always)]
    pub unsafe fn new_WasmExternalFunction(handle: Handle_WasmExternalFunction) -> Self { Self { handle_: handle } }
}

impl DirectHandle_TrustedPodArray_WireBytesRef {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_TrustedPodArray_WireBytesRef { self.handle_ }
}

impl DirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> Handle_WasmExportedFunction { self.handle_ }
}

impl DirectHandle_WasmCapiFunction {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_WasmCapiFunction { self.handle_.op_deref() }
}

// A variant of DirectHandle that is suitable for off-stack allocation.
// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked_JSFunction {
    pub base: DirectHandle_JSFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector_JSFunction {
    pub backing_: vector_DirectHandleUnchecked_JSFunction,
}

impl DirectHandleVector_Object {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        vector_DirectHandleUnchecked_Object::empty(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn emplace_back_Tagged_Object_Isolate_ptr_ref(
        this: *mut Self,
        args: Tagged_Object,
        args_2: *mut Isolate,
    ) {
        vector_DirectHandleUnchecked_Object::push_back(
            &raw mut (*this).backing_,
            &mut DirectHandleUnchecked_Object::new_DirectHandle_Object_ref(
                DirectHandle_Object::new_Tagged_Object_Isolate_ptr(args, args_2),
            ),
        );
    }
}
