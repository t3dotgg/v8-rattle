// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Data, Local_Object, Local_ObjectTemplate, Local_PrimitiveArray};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::PrimitiveArray;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::__atomic::memory_order::{memory_order, memory_order_relaxed, memory_order_release};
use crate::src::api::api::{DisposeTracedReference, GlobalizeTracedReference};
use crate::src::copies::lib::__atomic::atomic::__atomic_base_usize_ptr_0;

pub type TracedReferenceStoreMode = i32;
pub mod traced_reference_store_mode {
    pub const kInitializingStore: i32 = 0;
    pub const kAssigningStore: i32 = 1;
}

pub type TracedReferenceHandling = i32;
pub mod traced_reference_handling {
    pub const kDefault: i32 = 0;
    pub const kDroppable: i32 = 1;
}

// *
// An indirect handle, where the indirect pointer points to a GlobalHandles
// node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceBase {
    pub base: IndirectHandleBase,
}

impl TracedReferenceBase {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Data {
        if (*this).base.IsEmpty() {
            return Local_Data::new();
        }
        Local_Data::New_Data_ptr(isolate, IndirectHandleBase::value_Data_0(this as *const IndirectHandleBase))
    }

    // *
    // Returns true if this TracedReference is empty, i.e., has not been
    // assigned an object. This version of IsEmpty is thread-safe.
    #[inline]
    pub unsafe fn IsEmptyThreadSafe(this: *const Self) -> bool { Self::GetSlotThreadSafe(this).is_null() }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }

    // *
    // Update this reference in a thread-safe way.
    #[inline]
    pub unsafe fn SetSlotThreadSafe(this: *mut Self, new_val: *mut usize, order: memory_order) {
        __atomic_base_usize_ptr_0::store(
            IndirectHandleBase::slot(this as *mut IndirectHandleBase) as *mut __atomic_base_usize_ptr_0,
            new_val,
            order,
        );
    }

    // *
    // Get this reference in a thread-safe way
    #[inline]
    pub unsafe fn GetSlotThreadSafe(this: *const Self) -> *const usize {
        __atomic_base_usize_ptr_0::load(
            IndirectHandleBase::slot_const(this as *const IndirectHandleBase) as *const __atomic_base_usize_ptr_0,
            memory_order_relaxed,
        )
    }
}

// *
// A traced handle with copy and move semantics. The handle is to be used
// together as part of GarbageCollected objects (see v8-cppgc.h) or from stack
// and specifies edges from C++ objects to JavaScript.
//
// The exact semantics are:
// - Tracing garbage collections using CppHeap.
// - Non-tracing garbage collections refer to
//  |v8::EmbedderRootsHandler::IsRoot()| whether the handle should
// be treated as root or not.
//
// Note that the base class cannot be instantiated itself, use |TracedReference|
// instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_Object {
    pub base: TracedReferenceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_ObjectTemplate {
    pub base: TracedReferenceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_PrimitiveArray {
    pub base: TracedReferenceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_Value {
    pub base: TracedReferenceBase,
}

impl BasicTracedReference_Object {
    // *
    // Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Object {
        Local_Object::New_BasicTracedReference_Object_ref(isolate, this)
    }
}

impl BasicTracedReference_ObjectTemplate {
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_ObjectTemplate {
        Local_ObjectTemplate::New_BasicTracedReference_ObjectTemplate_ref(isolate, this)
    }
}

impl BasicTracedReference_PrimitiveArray {
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_PrimitiveArray {
        Local_PrimitiveArray::New_BasicTracedReference_PrimitiveArray_ref(isolate, this)
    }
}

impl BasicTracedReference_Object {
    // *
    // An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

impl BasicTracedReference_ObjectTemplate {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

impl BasicTracedReference_PrimitiveArray {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

// *
// A traced handle without destructor that clears the handle. The embedder needs
// to ensure that the handle is not accessed once the V8 object has been
// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Object {
    pub base: BasicTracedReference_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_ObjectTemplate {
    pub base: BasicTracedReference_ObjectTemplate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_PrimitiveArray {
    pub base: BasicTracedReference_PrimitiveArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Value {
    pub base: BasicTracedReference_Value,
}

impl TracedReference_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_ObjectTemplate::new() } }
}

impl TracedReference_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_PrimitiveArray::new() } }
}

impl TracedReference_Object {
    // *
    // Construct a TracedReference from a Local.
    //
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Object(this: *mut Self, isolate: *mut Isolate, that: Local_Object) {
        *(this as *mut BasicTracedReference_Object) = BasicTracedReference_Object::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Object::NewFromNonEmptyValue(
                isolate,
                Local_Object::op_deref(&raw const that),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl BasicTracedReference_Object {
    // --- Implementation ---
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut Object,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Object(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl BasicTracedReference_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut ObjectTemplate,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_ObjectTemplate(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl BasicTracedReference_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut PrimitiveArray,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_PrimitiveArray(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl TracedReferenceBase {
    #[inline(always)]
    pub unsafe fn Reset(this: *mut Self) {
        if (*this).base.IsEmpty() {
            return;
        }
        DisposeTracedReference(*IndirectHandleBase::slot(this as *mut IndirectHandleBase));
        Self::SetSlotThreadSafe(this, std::ptr::null_mut::<usize>(), memory_order_relaxed);
    }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_eq(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool {
    HandleHelper::EqualHandles_fc40(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn op_ne(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool { !op_eq(lhs, rhs) }

impl TracedReference_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn Reset_ObjectTemplate(this: *mut Self, isolate: *mut Isolate, other: *const Local_ObjectTemplate) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_ObjectTemplate::NewFromNonEmptyValue(
                isolate,
                Local_ObjectTemplate::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_PrimitiveArray {
    #[inline(always)]
    pub unsafe fn Reset_PrimitiveArray(this: *mut Self, isolate: *mut Isolate, other: *const Local_PrimitiveArray) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_PrimitiveArray::NewFromNonEmptyValue(
                isolate,
                Local_PrimitiveArray::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}
