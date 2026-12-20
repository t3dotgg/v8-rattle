// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::{HandleHelper, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Context, Local_CppHeapExternal, Local_Object, Local_Primitive, Local_Private};
use crate::include::v8_object::Private;
use crate::include::v8_traced_handle::{
    BasicTracedReference_Object, BasicTracedReference_Value, TracedReferenceBase, TracedReferenceHandling,
    TracedReferenceStoreMode, TracedReference_Object, TracedReference_Value, traced_reference_handling,
    traced_reference_store_mode,
};
use crate::include::v8_value::Value;
use crate::lib::__atomic::memory_order::memory_order_release;
use crate::src::api::api::{CopyTracedReference, GlobalizeTracedReference, MoveTracedReference};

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
pub struct BasicTracedReference_Context {
    pub base: TracedReferenceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_CppHeapExternal {
    pub base: TracedReferenceBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_Private {
    pub base: TracedReferenceBase,
}

impl BasicTracedReference_Private {
    // *
    // Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Private {
        Local_Private::New_BasicTracedReference_Private_ref(isolate, this)
    }
}

impl BasicTracedReference_Context {
    // *
    // An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

impl BasicTracedReference_CppHeapExternal {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

impl BasicTracedReference_Private {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

// *
// A traced handle without destructor that clears the handle. The embedder needs
// to ensure that the handle is not accessed once the V8 object has been
// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Context {
    pub base: BasicTracedReference_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_CppHeapExternal {
    pub base: BasicTracedReference_CppHeapExternal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Private {
    pub base: BasicTracedReference_Private,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Object_IsDroppable {
    pub _empty: u8,
}

impl TracedReference_Context {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_Context::new() } }
}

impl TracedReference_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_CppHeapExternal::new() } }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_Object::new() } }
}

impl TracedReference_Private {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_Private::new() } }

    // *
    // Construct a TracedReference from a Local.
    //
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Private(this: *mut Self, isolate: *mut Isolate, that: Local_Private) {
        *(this as *mut BasicTracedReference_Private) = BasicTracedReference_Private::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Private::NewFromNonEmptyValue(
                isolate,
                Local_Private::op_deref(&raw const that),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_Value {
    #[inline]
    pub unsafe fn ctor_Object_Isolate_ptr(this: *mut Self, isolate: *mut Isolate, that: Local_Object) {
        *(this as *mut BasicTracedReference_Value) = BasicTracedReference_Value::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Value::NewFromNonEmptyValue(
                isolate,
                Local_Object::op_deref(&raw const that) as *mut Value,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_Object {
    // *
    // Construct a droppable TracedReference from a Local. Droppable means that V8
    // is free to reclaim the pointee if it is unmodified and otherwise
    // unreachable
    //
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Object_IsDroppable(
        this: *mut Self,
        isolate: *mut Isolate,
        that: Local_Object,
        p3: TracedReference_Object_IsDroppable,
    ) {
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
                traced_reference_handling::kDroppable,
            ),
            memory_order_release,
        );
    }

    #[inline(always)]
    pub unsafe fn v8_ctor_TracedReference_Object_ref_266b2(this: *mut Self, other: *mut Self) {
        *(this as *mut BasicTracedReference_Object) = BasicTracedReference_Object::new();
        // Forward to operator=.
        Self::v8_op_assign_TracedReference_Object_ref_21268(this, other);
    }
}

impl TracedReference_Value {
    // *
    // Move constructor initializing TracedReference from an
    // existing one.
    #[inline(always)]
    pub unsafe fn ctor_Object(this: *mut Self, other: *mut TracedReference_Object) {
        *(this as *mut BasicTracedReference_Value) = BasicTracedReference_Value::new();
        // Forward to operator=.
        Self::op_assign_Object(this, other);
    }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn v8_ctor_TracedReference_Object_ref_44ebd(this: *mut Self, other: *const Self) {
        *(this as *mut BasicTracedReference_Object) = BasicTracedReference_Object::new();
        // Forward to operator=;
        Self::v8_op_assign_TracedReference_Object_ref_4a270(this, other);
    }
}

impl TracedReference_Value {
    // *
    // Copy constructor initializing TracedReference from an
    // existing one.
    #[inline(always)]
    pub unsafe fn ctor_Object_253(this: *mut Self, other: *const TracedReference_Object) {
        *(this as *mut BasicTracedReference_Value) = BasicTracedReference_Value::new();
        // Forward to operator=;
        Self::op_assign_Object_400(this, other);
    }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn As_Value(this: *const Self) -> *mut TracedReference_Value { this as *mut TracedReference_Value }
}

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn As_Object(this: *const Self) -> *mut TracedReference_Object { this as *mut TracedReference_Object }
}

impl BasicTracedReference_Context {
    // --- Implementation ---
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut Context,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Context(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl BasicTracedReference_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut CppHeapExternal,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_CppHeapExternal(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl BasicTracedReference_Private {
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut Private,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Private(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

#[inline(always)]
pub unsafe fn op_eq_Object(lhs: TracedReferenceBase, rhs: *const Local_Object) -> bool {
    HandleHelper::EqualHandles_TracedReferenceBase_Local_Object(lhs, rhs)
}

#[inline(always)]
pub unsafe fn op_ne_Object(lhs: TracedReferenceBase, rhs: *const Local_Object) -> bool { !op_eq_Object(lhs, rhs) }

impl TracedReference_Context {
    #[inline(always)]
    pub unsafe fn Reset_Context(this: *mut Self, isolate: *mut Isolate, other: *const Local_Context) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Context::NewFromNonEmptyValue(
                isolate,
                Local_Context::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_CppHeapExternal {
    #[inline(always)]
    pub unsafe fn Reset_CppHeapExternal(this: *mut Self, isolate: *mut Isolate, other: *const Local_CppHeapExternal) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_CppHeapExternal::NewFromNonEmptyValue(
                isolate,
                Local_CppHeapExternal::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn Reset_Object(this: *mut Self, isolate: *mut Isolate, other: *const Local_Object) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Object::NewFromNonEmptyValue(
                isolate,
                Local_Object::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_Private {
    #[inline(always)]
    pub unsafe fn Reset_Private(this: *mut Self, isolate: *mut Isolate, other: *const Local_Private) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Private::NewFromNonEmptyValue(
                isolate,
                Local_Private::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn Reset_Object(this: *mut Self, isolate: *mut Isolate, other: *const Local_Object) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Value::NewFromNonEmptyValue(
                isolate,
                Local_Object::op_deref(other) as *mut Value,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    #[inline(always)]
    pub unsafe fn Reset_Primitive(this: *mut Self, isolate: *mut Isolate, other: *const Local_Primitive) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Value::NewFromNonEmptyValue(
                isolate,
                Local_Primitive::op_deref(other) as *mut Value,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    #[inline(always)]
    pub unsafe fn op_assign_Object(this: *mut Self, rhs: *mut TracedReference_Object) -> *mut Self {
        Self::v8_op_assign_TracedReference_Value_ref_b3b98(this, TracedReference_Object::As_Value(rhs));
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_Object_400(this: *mut Self, rhs: *const TracedReference_Object) -> *mut Self {
        Self::v8_op_assign_TracedReference_Value_ref_9cd20(this, TracedReference_Object::As_Value(rhs));
        this
    }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn v8_op_assign_TracedReference_Object_ref_21268(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            MoveTracedReference(
                IndirectHandleBase::slot(&raw mut (*rhs).base.base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
            );
        }
        this
    }
}

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn v8_op_assign_TracedReference_Value_ref_b3b98(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            MoveTracedReference(
                IndirectHandleBase::slot(&raw mut (*rhs).base.base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
            );
        }
        this
    }
}

impl TracedReference_Object {
    #[inline(always)]
    pub unsafe fn v8_op_assign_TracedReference_Object_ref_4a270(this: *mut Self, rhs: *const Self) -> *mut Self {
        if this as *const Self != rhs {
            TracedReferenceBase::Reset(&raw mut (*this).base.base);
            if !(*rhs).base.base.base.IsEmpty() {
                CopyTracedReference(
                    IndirectHandleBase::slot_const(&raw const (*rhs).base.base.base) as *const *const usize,
                    IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                );
            }
        }
        this
    }
}

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn v8_op_assign_TracedReference_Value_ref_9cd20(this: *mut Self, rhs: *const Self) -> *mut Self {
        if this as *const Self != rhs {
            TracedReferenceBase::Reset(&raw mut (*this).base.base);
            if !(*rhs).base.base.base.IsEmpty() {
                CopyTracedReference(
                    IndirectHandleBase::slot_const(&raw const (*rhs).base.base.base) as *const *const usize,
                    IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                );
            }
        }
        this
    }
}
