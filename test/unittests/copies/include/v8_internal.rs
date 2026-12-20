// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_array_buffer::{ArrayBufferBase, SharedArrayBuffer};
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper, ValueHelper_kEmpty};
use crate::include::v8_local_handle::{
    Local_ArrayBuffer, Local_Data, Local_Integer, Local_Object, Local_SharedArrayBuffer, Local_Symbol, Local_Value,
};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::Number;
use crate::include::v8_script::{CompileHintsCollector, UnboundScript};
use crate::include::v8_template::{DictionaryTemplate, Signature};
use crate::include::v8_traced_handle::{TracedReferenceBase, TracedReference_Object};
use crate::include::v8_wasm::WasmModuleObject;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_DirectHandleUnchecked_Object_ptr, __wrap_iter_b176};
use crate::src::handles::handles::{
    DirectHandleUnchecked_Map, DirectHandleUnchecked_String_, DirectHandle_HeapNumber, DirectHandle_Map,
    DirectHandle_Object, DirectHandle_String_,
};
use crate::src::heap::heap::{Heap, StrongRootAllocator_usize};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_4bca, op_eq___wrap_iter_4bca_ref, op_eq___wrap_iter_DirectHandleUnchecked_Object_ptr_ref,
    op_eq___wrap_iter_b176_ref,
};
use crate::test_::unittests::copies::src::handles::handles::DirectHandleUnchecked_HeapNumber;

// The general version of this template behaves just as std::allocator, with
// the exception that the constructor takes the isolate as parameter. Only
// specialized versions, e.g., internal::StrongRootAllocator<internal::Address>
// and internal::StrongRootAllocator<v8::Local<T>> register the allocated range
// as strong roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StrongRootAllocator_Wrapped_5b13c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_StrongRootAllocator_Wrapped_5e260 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocator___list_node_usize_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocator___tree_node_usize_void_ptr {
    pub _empty: u8,
}

impl internal_StrongRootAllocator_Wrapped_5b13c {
    #[inline]
    pub unsafe fn new_Heap(p1: *mut Heap) -> Self { Self { _empty: 0 } }
}

impl internal_StrongRootAllocator_Wrapped_5e260 {
    #[inline]
    pub unsafe fn new_Heap(p1: *mut Heap) -> Self { Self { _empty: 0 } }
}

impl StrongRootAllocator___list_node_usize_void_ptr {
    #[inline]
    pub unsafe fn new_usize(other: *const StrongRootAllocator_usize) -> Self { Self { _empty: 0 } }
}

impl StrongRootAllocator___tree_node_usize_void_ptr {
    #[inline]
    pub unsafe fn new_usize(other: *const StrongRootAllocator_usize) -> Self { Self { _empty: 0 } }
}

// A class of iterators that wrap some different iterator type.
// If specified, ElementType is the type of element accessed by the wrapper
// iterator; in this case, the actual reference and pointer types of Iterator
// must be convertible to ElementType& and ElementType*, respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_7896 {
    pub it_: __wrap_iter_4bca,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_f9fe {
    pub it_: __wrap_iter_DirectHandleUnchecked_Object_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_8bc9 {
    pub it_: __wrap_iter_b176,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_4d69 {
    pub it_: *mut DirectHandleUnchecked_HeapNumber,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_c67b {
    pub it_: *mut DirectHandleUnchecked_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_1dcb {
    pub it_: *mut DirectHandleUnchecked_String_,
}

impl WrappedIterator_7896 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_4bca) -> Self { Self { it_: it } }
}

impl WrappedIterator_f9fe {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_DirectHandleUnchecked_Object_ptr) -> Self { Self { it_: it } }
}

impl WrappedIterator_8bc9 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_b176) -> Self { Self { it_: it } }
}

impl WrappedIterator_4d69 {
    #[inline]
    pub unsafe fn new(it: *mut DirectHandleUnchecked_HeapNumber) -> Self { Self { it_: it } }
}

impl WrappedIterator_c67b {
    #[inline]
    pub unsafe fn new(it: *mut DirectHandleUnchecked_Map) -> Self { Self { it_: it } }
}

impl WrappedIterator_1dcb {
    #[inline]
    pub unsafe fn new(it: *mut DirectHandleUnchecked_String_) -> Self { Self { it_: it } }
}

impl WrappedIterator_7896 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_HeapNumber { self.it_.op_deref() as *mut DirectHandle_HeapNumber }
}

impl WrappedIterator_f9fe {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_Object { self.it_.op_deref() as *mut DirectHandle_Object }
}

impl WrappedIterator_8bc9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_String_ { self.it_.op_deref() as *mut DirectHandle_String_ }
}

impl WrappedIterator_4d69 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_HeapNumber { self.it_ as *mut DirectHandle_HeapNumber }
}

impl WrappedIterator_c67b {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_Map { self.it_ as *mut DirectHandle_Map }
}

impl WrappedIterator_1dcb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_String_ { self.it_ as *mut DirectHandle_String_ }
}

impl WrappedIterator_7896 {
    #[inline]
    pub unsafe fn op_eq_c30e(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_4bca_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_f9fe {
    #[inline]
    pub unsafe fn op_eq_1684(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_DirectHandleUnchecked_Object_ptr_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_8bc9 {
    #[inline]
    pub unsafe fn op_eq_4fc2(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_b176_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_4d69 {
    #[inline]
    pub unsafe fn op_eq_b44e(self, other: *const Self) -> bool { self.it_ == *Self::base(other) }
}

impl WrappedIterator_c67b {
    #[inline]
    pub unsafe fn op_eq_de57(self, other: *const Self) -> bool { self.it_ == *Self::base(other) }
}

impl WrappedIterator_1dcb {
    #[inline]
    pub unsafe fn op_eq_8c88(self, other: *const Self) -> bool { self.it_ == *Self::base(other) }
}

impl WrappedIterator_7896 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_4bca::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_f9fe {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_DirectHandleUnchecked_Object_ptr::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_8bc9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_b176::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_4d69 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

impl WrappedIterator_c67b {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

impl WrappedIterator_1dcb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

impl WrappedIterator_7896 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_4bca { &raw const (*this).it_ }
}

impl WrappedIterator_f9fe {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_DirectHandleUnchecked_Object_ptr {
        &raw const (*this).it_
    }
}

impl WrappedIterator_8bc9 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_b176 { &raw const (*this).it_ }
}

impl WrappedIterator_4d69 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DirectHandleUnchecked_HeapNumber { &raw const (*this).it_ }
}

impl WrappedIterator_c67b {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DirectHandleUnchecked_Map { &raw const (*this).it_ }
}

impl WrappedIterator_1dcb {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DirectHandleUnchecked_String_ { &raw const (*this).it_ }
}

impl ValueHelper {
    #[inline(always)]
    pub unsafe fn IsEmpty_ArrayBufferBase(value: *mut ArrayBufferBase) -> bool {
        Self::ValueAsRepr_ArrayBufferBase(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_CppHeapExternal(value: *mut CppHeapExternal) -> bool {
        Self::ValueAsRepr_CppHeapExternal(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Number(value: *mut Number) -> bool {
        Self::ValueAsRepr_Number(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_UnboundScript(value: *mut UnboundScript) -> bool {
        Self::ValueAsRepr_UnboundScript(value) == *ValueHelper_kEmpty.p()
    }

    // Returns a handle's "value" for all kinds of abstract handles. For Local,
    // it is equivalent to `*handle`. The variadic parameters support handle
    // types with extra type parameters, like `Persistent<T, M>`.
    #[inline(always)]
    pub unsafe fn HandleAsValue_TracedReference_Object(handle: *const TracedReference_Object) -> *mut Object {
        IndirectHandleBase::value_Object_0(&raw const (*handle).base.base.base)
    }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_ArrayBufferBase(value: *const ArrayBufferBase) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_CppHeapExternal(value: *const CppHeapExternal) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Number(value: *const Number) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Signature(value: *const Signature) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_UnboundScript(value: *const UnboundScript) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn SlotAsValue_CompileHintsCollector_0_usize(slot: *mut usize) -> *mut CompileHintsCollector {
        slot as *mut CompileHintsCollector
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_DictionaryTemplate_0_usize(slot: *mut usize) -> *mut DictionaryTemplate {
        slot as *mut DictionaryTemplate
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_SharedArrayBuffer_1_usize(slot: *mut usize) -> *mut SharedArrayBuffer {
        slot as *mut SharedArrayBuffer
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_UnboundScript_1_usize(slot: *mut usize) -> *mut UnboundScript {
        slot as *mut UnboundScript
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmModuleObject_1_usize(slot: *mut usize) -> *mut WasmModuleObject {
        slot as *mut WasmModuleObject
    }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_ArrayBufferBase(value: *const ArrayBufferBase) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_CppHeapExternal(value: *const CppHeapExternal) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Number(value: *const Number) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_UnboundScript(value: *const UnboundScript) -> *mut usize { value as *mut usize }
}

impl HandleHelper {
    // *
    // Checks whether two handles are equal.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict equality.
    // For primitives, such as numbers or strings, a `false` return value does not
    // indicate that the values aren't equal in the JavaScript sense.
    // Use `Value::StrictEquals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn EqualHandles_Local_ArrayBuffer_Local_Value(lhs: Local_ArrayBuffer, rhs: *const Local_Value) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Data_Local_Symbol(lhs: Local_Data, rhs: *const Local_Symbol) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Object_Local_Object(lhs: Local_Object, rhs: *const Local_Object) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_11d7(lhs: Local_SharedArrayBuffer, rhs: *const Local_SharedArrayBuffer) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_f3a9(lhs: Local_SharedArrayBuffer, rhs: *const Local_Value) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Integer(lhs: Local_Value, rhs: *const Local_Integer) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Object(lhs: Local_Value, rhs: *const Local_Object) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_TracedReferenceBase_Local_Object(
        lhs: TracedReferenceBase,
        rhs: *const Local_Object,
    ) -> bool {
        if lhs.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_fc40(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool {
        if lhs.base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        lhs.base.ptr() == (*rhs).base.ptr()
    }
}
