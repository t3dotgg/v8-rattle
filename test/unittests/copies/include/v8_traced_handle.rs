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
    BasicTracedReference, TracedReference, TracedReferenceBase, TracedReferenceHandling, TracedReferenceStoreMode,
};
use crate::include::v8_value::Value;
use crate::lib::atomic::MEMORY_ORDER_RELEASE;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsDroppable {
    pub _empty: u8,
}

impl TracedReference<Value> {
    /// *
    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn construct_with_isolate_object(this: *mut Self, isolate: *mut Isolate, that: Local<Object>) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        if that.base.base.is_empty() {
            return;
        }
        TracedReferenceBase::set_slot_thread_safe(
            &raw mut (*this).base.base,
            BasicTracedReference::<Value>::new_from_non_empty_value(
                isolate,
                Local::<Object>::deref(&raw const that) as *mut Value,
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// *
    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct(this: *mut Self, other: *mut TracedReference<Object>) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        // Forward to operator=.
        Self::assign(this, other);
    }

    /// *
    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_from_object(this: *mut Self, other: *const TracedReference<Object>) {
        *(this as *mut BasicTracedReference<Value>) = BasicTracedReference::<Value>::new();
        // Forward to operator=;
        Self::assign_object(this, other);
    }

    /// *
    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign(this: *mut Self, rhs: *mut TracedReference<Object>) -> *mut Self {
        Self::assign_move(this, TracedReference::<Object>::as_::<Value>(rhs));
        this
    }

    /// *
    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_object(this: *mut Self, rhs: *const TracedReference<Object>) -> *mut Self {
        Self::assign_rhs(this, TracedReference::<Object>::as_::<Value>(rhs));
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
    pub unsafe fn construct_with_isolate_object(
        this: *mut Self,
        isolate: *mut Isolate,
        that: Local<Object>,
        p3: IsDroppable,
    ) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        if that.base.base.is_empty() {
            return;
        }
        TracedReferenceBase::set_slot_thread_safe(
            &raw mut (*this).base.base,
            BasicTracedReference::<Object>::new_from_non_empty_value(
                isolate,
                Local::<Object>::deref(&raw const that),
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Droppable,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// *
    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        // Forward to operator=.
        Self::assign_move(this, other);
    }

    /// *
    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        *(this as *mut BasicTracedReference<Object>) = BasicTracedReference::<Object>::new();
        // Forward to operator=;
        Self::assign_rhs(this, other);
    }
}

#[inline(always)]
pub unsafe fn eq(lhs: TracedReferenceBase, rhs: *const Local<Object>) -> bool {
    HandleHelper::equal_handles_object(lhs, rhs)
}

#[inline(always)]
pub unsafe fn ne(lhs: TracedReferenceBase, rhs: *const Local<Object>) -> bool { !eq(lhs, rhs) }
