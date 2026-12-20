// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::include::v8_handle_base::{StackAllocated_0, StackAllocated_0_no_checking_tag};
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_Object,
    DirectHandle_PromiseCapability, DirectHandle_SharedFunctionInfo, HandleBase, Handle_DataHandler,
    Handle_FixedArrayBase, Handle_FixedDoubleArray, Handle_GlobalDictionary, Handle_HeapObject, Handle_JSAny,
    Handle_JSReceiver, Handle_JSTypedArray, Handle_LoadHandler, Handle_Object, Handle_PromiseCapability,
    Handle_SharedFunctionInfo, Handle_Smi,
};
use crate::src::objects::tagged::Tagged_DataHandler;
use crate::test_::cctest::copies::lib::__vector::vector::vector_DirectHandleUnchecked_FixedArray;

#[inline]
pub unsafe fn Is_Smi_Object(value: Handle_Object) -> bool {
    crate::src::objects::casting::Is_Smi_Object(value.op_deref())
}

#[inline]
pub unsafe fn Is_Smi_JSAny(value: Handle_JSAny) -> bool {
    crate::test_::cctest::copies::src::objects::casting::Is_Smi_JSAny(value.op_deref())
}

#[inline]
pub unsafe fn UncheckedCast_Object_Smi(value: Handle_Smi) -> Handle_Object {
    Handle_Object::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_PromiseCapability_Object(value: Handle_Object) -> Handle_PromiseCapability {
    Handle_PromiseCapability::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_ef92(value: Handle_SharedFunctionInfo) -> Handle_SharedFunctionInfo {
    Handle_SharedFunctionInfo::new_usize_ptr(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_JSAnyNotSmi_JSAny(value: Handle_JSAny) -> Handle_JSAnyNotSmi {
    Handle_JSAnyNotSmi::new(value.base.location())
}

#[inline]
pub unsafe fn UncheckedCast_Map_Object(value: DirectHandle_Object) -> DirectHandle_Map {
    DirectHandle_Map::new_Map(crate::src::handles::handles::UncheckedCast_Map_Object(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_PromiseCapability_Object_DirectHandle_Object(
    value: DirectHandle_Object,
) -> DirectHandle_PromiseCapability {
    DirectHandle_PromiseCapability::new_PromiseCapability(UncheckedCast_PromiseCapability_Object(value.handle_))
}

#[inline]
pub unsafe fn UncheckedCast_529f(value: DirectHandle_SharedFunctionInfo) -> DirectHandle_SharedFunctionInfo {
    DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(UncheckedCast_ef92(value.handle_))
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
pub struct Handle_JSAnyNotSmi {
    pub base: HandleBase,
}

impl Handle_JSAnyNotSmi {
    #[inline(always)]
    pub unsafe fn new(location: *mut usize) -> Self { Self { base: HandleBase::new(location) } }
}

impl Handle_DataHandler {
    // Constructor for handling automatic up casting.
    // Ex. Handle<JSFunction> can be passed when Handle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_LoadHandler(handle: Handle_LoadHandler) -> Self { Self { base: handle.base } }
}

impl Handle_HeapObject {
    #[inline(always)]
    pub unsafe fn new_JSAnyNotSmi(handle: Handle_JSAnyNotSmi) -> Self { Self { base: handle.base } }
}

impl Handle_Object {
    #[inline(always)]
    pub unsafe fn new_GlobalDictionary(handle: Handle_GlobalDictionary) -> Self { Self { base: handle.base } }
}

// ----------------------------------------------------------------------------
// When conservative stack scanning is disabled, DirectHandle is a wrapper
// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
// semantics, DirectHandle be implicitly created from an IndirectHandle, but
// does not implicitly convert to an IndirectHandle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandle_DataHandler {
    pub handle_: Handle_DataHandler,
}

impl DirectHandle_DataHandler {
    #[inline(always)]
    pub unsafe fn new_DataHandler(handle: Handle_DataHandler) -> Self { Self { handle_: handle } }
}

impl DirectHandle_JSReceiver {
    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: Handle_JSTypedArray) -> Self {
        Self { handle_: Handle_JSReceiver::new_JSTypedArray(handle) }
    }
}

impl DirectHandle_Object {
    #[inline(always)]
    pub unsafe fn new_FixedArrayBase(handle: Handle_FixedArrayBase) -> Self {
        Self { handle_: Handle_Object::new_FixedArrayBase(handle) }
    }

    #[inline(always)]
    pub unsafe fn new_FixedDoubleArray(handle: Handle_FixedDoubleArray) -> Self {
        Self { handle_: Handle_Object::new_FixedDoubleArray(handle) }
    }
}

impl DirectHandle_JSAny {
    #[inline(always)]
    pub unsafe fn new_JSTypedArray(handle: Handle_JSTypedArray) -> Self {
        Self { handle_: Handle_JSAny::new_JSTypedArray(handle) }
    }
}

impl DirectHandle_DataHandler {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> Tagged_DataHandler { self.handle_.op_deref() }
}

impl DirectHandle_FixedArray {
    #[inline]
    pub unsafe fn new_DirectHandle_FixedArray_ref(other: Self, do_not_check: StackAllocated_0_no_checking_tag) -> Self {
        _ = StackAllocated_0::new(do_not_check);
        Self { handle_: other.handle_ }
    }
}

// A variant of DirectHandle that is suitable for off-stack allocation.
// Used internally by DirectHandleVector<T>. Not to be used directly!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleUnchecked_FixedArray {
    pub base: DirectHandle_FixedArray,
}

impl DirectHandleUnchecked_FixedArray {
    // Implicit conversion from handles.
    // NOLINTNEXTLINE(runtime/explicit)
    #[inline]
    pub unsafe fn new(other: DirectHandle_FixedArray) -> Self {
        Self { base: DirectHandle_FixedArray::new_DirectHandle_FixedArray_ref(other, StackAllocated_0::do_not_check) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectHandleVector_FixedArray {
    pub backing_: vector_DirectHandleUnchecked_FixedArray,
}

impl DirectHandleVector_FixedArray {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: DirectHandle_FixedArray) {
        vector_DirectHandleUnchecked_FixedArray::push_back(
            &raw mut (*this).backing_,
            &mut DirectHandleUnchecked_FixedArray::new(x),
        );
    }
}
