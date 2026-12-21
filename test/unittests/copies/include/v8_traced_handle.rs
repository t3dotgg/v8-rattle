// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_internal::HandleHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::{
    BasicTracedReference, TracedReference, TracedReferenceBase, TracedReferenceHandling, TracedReferenceStoreMode,
};
use crate::include::v8_value::Value;
use crate::lib::atomic::MEMORY_ORDER_RELEASE;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsDroppable {
    pub _empty: u8,
}

impl TracedReference<Value> {
    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn construct_with_isolate_object(&self, isolate: Ptr<Isolate>, that: Local<Object>) {
        *self.p().cast::<BasicTracedReference<Value>>().m() = BasicTracedReference::new();
        if that.base.is_empty() {
            return;
        }
        self.set_slot_thread_safe(
            BasicTracedReference::<Value>::new_from_non_empty_value(
                isolate,
                that.deref().cast(),
                self.slot_mut(),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct(&self, other: Ptr<TracedReference<Object>>) {
        *self.p().cast::<BasicTracedReference<Value>>().m() = BasicTracedReference::new();
        // Forward to operator=.
        self.assign(other);
    }

    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_from_copy(&self, other: Ptr<TracedReference<Object>>) {
        *self.p().cast::<BasicTracedReference<Value>>().m() = BasicTracedReference::new();
        // Forward to operator=;
        self.assign_copy(other);
    }

    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign(&self, rhs: Ptr<TracedReference<Object>>) -> Ptr<Self> {
        self.assign_move(rhs.as_::<Value>());
        self.p()
    }

    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_copy(&self, rhs: Ptr<TracedReference<Object>>) -> Ptr<Self> {
        self.assign_rhs(rhs.as_::<Value>());
        self.p()
    }
}

impl TracedReference<Object> {
    /// Construct a droppable TracedReference from a Local. Droppable means that V8
    /// is free to reclaim the pointee if it is unmodified and otherwise
    /// unreachable
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn construct_with_isolate_object(&self, isolate: Ptr<Isolate>, that: Local<Object>, p3: IsDroppable) {
        *self.p().cast::<BasicTracedReference<Object>>().m() = BasicTracedReference::new();
        if that.base.is_empty() {
            return;
        }
        self.set_slot_thread_safe(
            BasicTracedReference::new_from_non_empty_value(
                isolate,
                that.deref(),
                self.slot_mut(),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Droppable,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Move constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<BasicTracedReference<Object>>().m() = BasicTracedReference::new();
        // Forward to operator=.
        self.assign_move(other);
    }

    /// Copy constructor initializing TracedReference from an
    /// existing one.
    #[inline(always)]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        *self.p().cast::<BasicTracedReference<Object>>().m() = BasicTracedReference::new();
        // Forward to operator=;
        self.assign_rhs(other);
    }
}

#[inline(always)]
pub unsafe fn eq(lhs: TracedReferenceBase, rhs: Ptr<Local<Object>>) -> bool {
    HandleHelper::equal_handles_object(lhs, rhs)
}

#[inline(always)]
pub unsafe fn ne(lhs: TracedReferenceBase, rhs: Ptr<Local<Object>>) -> bool { !eq(lhs, rhs) }
