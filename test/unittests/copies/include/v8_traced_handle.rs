// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::HandleHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::{
    BasicTracedReference, TracedReference, TracedReferenceBase, traced_reference_handling, traced_reference_store_mode,
};
use crate::include::v8_value::Value;
use crate::lib::__atomic::memory_order::memory_order_release;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Object_IsDroppable {
    pub _empty: u8,
}

impl TracedReference<Value> {
    /// *
    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Object_Isolate_ptr_Local_Object_184(
        this: *mut Self,
        isolate: *mut Isolate,
        that: Local<Object>,
    ) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference::<Value>::NewFromNonEmptyValue(
                isolate,
                Local::<Object>::op_deref(&raw const that) as *mut Value,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }

    /// *
    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn ctor_Object(this: *mut Self, other: *mut TracedReference<Object>) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        // Forward to operator=.
        Self::op_assign_Object(this, other);
    }

    /// *
    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn ctor_Object_253(this: *mut Self, other: *const TracedReference<Object>) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        // Forward to operator=;
        Self::op_assign_Object_400(this, other);
    }

    /// *
    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn op_assign_Object(this: *mut Self, rhs: *mut TracedReference<Object>) -> *mut Self {
        Self::v8_op_assign_T_fe425(this, TracedReference::<Object>::As::<Value>(rhs));
        this
    }

    /// *
    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn op_assign_Object_400(this: *mut Self, rhs: *const TracedReference<Object>) -> *mut Self {
        Self::v8_op_assign_T_0fc3d(this, TracedReference::<Object>::As::<Value>(rhs));
        this
    }
}

impl TracedReference<Object> {
    /// *
    /// Construct a droppable TracedReference from a Local. Droppable means that V8
    /// is free to reclaim the pointee if it is unmodified and otherwise
    /// unreachable
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn ctor_Object_Isolate_ptr_Local_Object_IsDroppable_206(
        this: *mut Self,
        isolate: *mut Isolate,
        that: Local<Object>,
        p3: TracedReference_Object_IsDroppable,
    ) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        if that.base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference::<Object>::NewFromNonEmptyValue(
                isolate,
                Local::<Object>::op_deref(&raw const that),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kInitializingStore,
                traced_reference_handling::kDroppable,
            ),
            memory_order_release,
        );
    }

    /// *
    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn v8_ctor_TracedReference_Object_ref_266b2(this: *mut Self, other: *mut Self) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        // Forward to operator=.
        Self::v8_op_assign_T_fe425(this, other);
    }

    /// *
    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn v8_ctor_TracedReference_Object_ref_44ebd(this: *mut Self, other: *const Self) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        // Forward to operator=;
        Self::v8_op_assign_T_0fc3d(this, other);
    }
}

#[inline(always)]
pub unsafe fn op_eq_Object(lhs: TracedReferenceBase, rhs: *const Local<Object>) -> bool {
    HandleHelper::EqualHandles_TracedReferenceBase_Local_Object(lhs, rhs)
}

#[inline(always)]
pub unsafe fn op_ne_Object(lhs: TracedReferenceBase, rhs: *const Local<Object>) -> bool { !op_eq_Object(lhs, rhs) }
