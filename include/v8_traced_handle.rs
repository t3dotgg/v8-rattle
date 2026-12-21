// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_data::Data;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::New;
use crate::lib::atomic::{
    AtomicBaseFalse, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __cxx_atomic_base_impl, memory_order,
};
use crate::src::api::api::{
    copy_traced_reference, dispose_traced_reference, globalize_traced_reference, move_traced_reference,
};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HandleHelper;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TracedReferenceStoreMode {
    InitializingStore,
    AssigningStore,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TracedReferenceHandling {
    /// See EmbedderRootsHandler::IsRoot().
    Default,
    Droppable,
}

/// An indirect handle, where the indirect pointer points to a GlobalHandles
/// node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceBase {
    pub base: IndirectHandleBase,
}

rt::derives!(TracedReferenceBase, base: IndirectHandleBase);

impl TracedReferenceBase {
    /// Construct a Local<Data> from this handle.
    #[inline(always)]
    pub unsafe fn get(&self, isolate: Ptr<Isolate>) -> Local<Data> {
        if self.is_empty() {
            return Local::new();
        }
        Local::make_ptr(isolate, self.value::<Data>())
    }

    /// Returns true if this TracedReference is empty, i.e., has not been
    /// assigned an object. This version of is_empty is thread-safe.
    #[inline]
    pub unsafe fn is_empty_thread_safe(&self) -> bool { self.get_slot_thread_safe().is_null() }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }

    /// Update this reference in a thread-safe way.
    #[inline]
    pub unsafe fn set_slot_thread_safe(&self, new_val: Ptr<usize>, order: memory_order) {
        self.slot_mut().cast::<AtomicBaseFalse<Ptr<usize>, __cxx_atomic_base_impl<Ptr<usize>>>>().store(new_val, order);
    }

    /// Get this reference in a thread-safe way
    #[inline]
    pub unsafe fn get_slot_thread_safe(&self) -> Ptr<usize> {
        self.slot().cast::<AtomicBaseFalse<Ptr<usize>, __cxx_atomic_base_impl<Ptr<usize>>>>().load(MEMORY_ORDER_RELAXED)
    }
}

/// A traced handle with copy and move semantics. The handle is to be used
/// together as part of GarbageCollected objects (see v8-cppgc.h) or from stack
/// and specifies edges from C++ objects to JavaScript.
///
/// The exact semantics are:
/// - Tracing garbage collections using CppHeap.
/// - Non-tracing garbage collections refer to
///  |v8::EmbedderRootsHandler::IsRoot()| whether the handle should
/// be treated as root or not.
///
/// Note that the base class cannot be instantiated itself, use |TracedReference|
/// instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference<T> {
    pub base: TracedReferenceBase,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] BasicTracedReference<T>, base: TracedReferenceBase);

impl<T: Copy> BasicTracedReference<T> {
    /// Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn get(&self, isolate: Ptr<Isolate>) -> Local<T> {
        Local::make_basic_traced_reference(isolate, self.p())
    }

    /// An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new(), _of: PhantomData } }

    /// --- Implementation ---
    #[inline(always)]
    pub unsafe fn new_from_non_empty_value(
        isolate: Ptr<Isolate>,
        that: Ptr<T>,
        slot: Ptr<Ptr<usize>>,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> Ptr<usize> {
        globalize_traced_reference(
            isolate.cast(),
            ValueHelper::value_as_address(that),
            slot.cast(),
            store_mode,
            reference_handling,
        )
    }
}

/// A traced handle without destructor that clears the handle. The embedder needs
/// to ensure that the handle is not accessed once the V8 object has been
/// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference<T> {
    pub base: BasicTracedReference<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] TracedReference<T>, base: BasicTracedReference<T>);

impl<T: Copy> TracedReference<T> {
    /// An empty TracedReference without storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference::new(), _of: PhantomData } }

    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, that: Local<T>) {
        *self.p().cast::<BasicTracedReference<T>>().m() = BasicTracedReference::new();
        if that.base.is_empty() {
            return;
        }
        self.set_slot_thread_safe(
            BasicTracedReference::new_from_non_empty_value(
                isolate,
                that.deref(),
                self.slot_mut(),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline(always)]
    pub unsafe fn as_<S: Copy>(&self) -> Ptr<TracedReference<S>> { self.p().cast() }

    /// Always resets the reference. Creates a new reference from `other` if it is
    /// non-empty.
    #[inline(always)]
    pub unsafe fn reset(&self, isolate: Ptr<Isolate>, other: Ptr<Local<T>>) {
        TracedReferenceBase::reset(self);
        if other.base.is_empty() {
            return;
        }
        self.set_slot_thread_safe(
            BasicTracedReference::new_from_non_empty_value(
                isolate,
                (*other).deref(),
                self.slot_mut(),
                TracedReferenceStoreMode::AssigningStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline(always)]
    pub unsafe fn reset_2<S: Copy>(&self, isolate: Ptr<Isolate>, other: Ptr<Local<S>>) {
        TracedReferenceBase::reset(self);
        if other.base.is_empty() {
            return;
        }
        self.set_slot_thread_safe(
            BasicTracedReference::<T>::new_from_non_empty_value(
                isolate,
                (*other).deref().cast(),
                self.slot_mut(),
                TracedReferenceStoreMode::AssigningStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_move(&self, rhs: Ptr<Self>) -> Ptr<Self> {
        if self.p() != rhs {
            move_traced_reference(rhs.slot_mut(), self.slot_mut());
        }
        self.p()
    }

    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_rhs(&self, rhs: Ptr<Self>) -> Ptr<Self> {
        if self.p() != rhs {
            TracedReferenceBase::reset(self);
            if !rhs.is_empty() {
                copy_traced_reference(rhs.slot(), self.slot_mut());
            }
        }
        self.p()
    }
}

impl<T: Copy> New for TracedReference<T> {
    #[inline(always)]
    unsafe fn new() -> Self { TracedReference::<T>::new() }
}

impl TracedReferenceBase {
    /// If non-empty, destroy the underlying storage cell. |is_empty| will return
    /// true after this call.
    #[inline(always)]
    pub unsafe fn reset(&self) {
        if self.is_empty() {
            return;
        }
        dispose_traced_reference(*self.slot_mut());
        self.set_slot_thread_safe(Ptr::null(), MEMORY_ORDER_RELAXED);
    }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn eq(lhs: TracedReferenceBase, rhs: Ptr<TracedReferenceBase>) -> bool {
    HandleHelper::equal_handles_traced_reference_base(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn ne(lhs: TracedReferenceBase, rhs: Ptr<TracedReferenceBase>) -> bool { !eq(lhs, rhs) }

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_traced_handle.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
