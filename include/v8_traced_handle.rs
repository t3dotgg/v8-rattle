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
use crate::lib::atomic::{MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl, memory_order};
use crate::src::api::api::{
    copy_traced_reference, dispose_traced_reference, globalize_traced_reference, move_traced_reference,
};
use crate::src::execution::isolate;
use crate::test_::unittests::heap::heap_utils::Get;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::HandleHelper;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::memory_pool::ConstructMove;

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

impl TracedReferenceBase {
    /// Construct a Local<Data> from this handle.
    #[inline(always)]
    pub unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<Data> {
        if (*this).base.is_empty() {
            return Local::new();
        }
        Local::make_ptr(isolate, IndirectHandleBase::value::<Data>(this as *const IndirectHandleBase))
    }

    /// Returns true if this TracedReference is empty, i.e., has not been
    /// assigned an object. This version of IsEmpty is thread-safe.
    #[inline]
    pub unsafe fn is_empty_thread_safe(this: *const Self) -> bool { Self::get_slot_thread_safe(this).is_null() }

    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: IndirectHandleBase::new() } }

    /// Update this reference in a thread-safe way.
    #[inline]
    pub unsafe fn set_slot_thread_safe(this: *mut Self, new_val: *mut usize, order: memory_order) {
        __atomic_base::<*mut usize, __cxx_atomic_base_impl<*mut usize>>::store(
            IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase)
                as *mut __atomic_base<*mut usize, __cxx_atomic_base_impl<*mut usize>>,
            new_val,
            order,
        );
    }

    /// Get this reference in a thread-safe way
    #[inline]
    pub unsafe fn get_slot_thread_safe(this: *const Self) -> *const usize {
        __atomic_base::<*mut usize, __cxx_atomic_base_impl<*mut usize>>::load(
            IndirectHandleBase::slot(this as *const IndirectHandleBase)
                as *const __atomic_base<*mut usize, __cxx_atomic_base_impl<*mut usize>>,
            MEMORY_ORDER_RELAXED,
        )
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BasicTracedReference<T> {
    /// Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        Local::<T>::make_basic_traced_reference(isolate, this)
    }

    /// An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new(), _of: std::marker::PhantomData } }

    /// --- Implementation ---
    #[inline(always)]
    pub unsafe fn new_from_non_empty_value(
        isolate: *mut Isolate,
        that: *mut T,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        globalize_traced_reference(
            isolate as *mut isolate::Isolate,
            ValueHelper::value_as_address::<T>(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl<T: Copy> Get<T> for BasicTracedReference<T> {
    #[inline(always)]
    unsafe fn get(this: *const Self, isolate: *mut Isolate) -> Local<T> {
        BasicTracedReference::<T>::get(this, isolate)
    }
}

/// A traced handle without destructor that clears the handle. The embedder needs
/// to ensure that the handle is not accessed once the V8 object has been
/// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference<T> {
    pub base: BasicTracedReference<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TracedReference<T> {
    /// An empty TracedReference without storage cell.
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference::<T>::new(), _of: std::marker::PhantomData } }

    /// Construct a TracedReference from a Local.
    ///
    /// When the Local is non-empty, a new storage cell is created
    /// pointing to the same object.
    #[inline]
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, that: Local<T>) {
        *(this as *mut BasicTracedReference<T>) = BasicTracedReference::<T>::new();
        if that.base.base.is_empty() {
            return;
        }
        TracedReferenceBase::set_slot_thread_safe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::new_from_non_empty_value(
                isolate,
                Local::<T>::deref(&raw const that),
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                TracedReferenceStoreMode::InitializingStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline(always)]
    pub unsafe fn as_<S: Copy>(this: *const Self) -> *mut TracedReference<S> { this as *mut TracedReference<S> }

    /// Always resets the reference. Creates a new reference from `other` if it is
    /// non-empty.
    #[inline(always)]
    pub unsafe fn reset(this: *mut Self, isolate: *mut Isolate, other: *const Local<T>) {
        TracedReferenceBase::reset(&raw mut (*this).base.base);
        if (*other).base.base.is_empty() {
            return;
        }
        TracedReferenceBase::set_slot_thread_safe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::new_from_non_empty_value(
                isolate,
                Local::<T>::deref(other),
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                TracedReferenceStoreMode::AssigningStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline(always)]
    pub unsafe fn reset_2<S: Copy>(this: *mut Self, isolate: *mut Isolate, other: *const Local<S>) {
        TracedReferenceBase::reset(&raw mut (*this).base.base);
        if (*other).base.base.is_empty() {
            return;
        }
        TracedReferenceBase::set_slot_thread_safe(
            &raw mut (*this).base.base,
            BasicTracedReference::<T>::new_from_non_empty_value(
                isolate,
                Local::<S>::deref(other) as *mut T,
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                TracedReferenceStoreMode::AssigningStore,
                TracedReferenceHandling::Default,
            ),
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Move assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_move(this: *mut Self, rhs: *mut Self) -> *mut Self {
        if this != rhs {
            move_traced_reference(
                IndirectHandleBase::slot_mut(&raw mut (*rhs).base.base.base),
                IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
            );
        }
        this
    }

    /// Copy assignment operator initializing TracedReference from an existing one.
    #[inline(always)]
    pub unsafe fn assign_rhs(this: *mut Self, rhs: *const Self) -> *mut Self {
        if this as *const Self != rhs {
            TracedReferenceBase::reset(&raw mut (*this).base.base);
            if !(*rhs).base.base.base.is_empty() {
                copy_traced_reference(
                    IndirectHandleBase::slot(&raw const (*rhs).base.base.base) as *const *const usize,
                    IndirectHandleBase::slot_mut(&raw mut (*this).base.base.base),
                );
            }
        }
        this
    }
}

impl<T: Copy> New for TracedReference<T> {
    #[inline(always)]
    unsafe fn new() -> Self { TracedReference::<T>::new() }
}

#[cfg(feature = "unittests")]
rt::forward!(TracedReference<Object> as ConstructMove<*mut TracedReference<Object>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = TracedReference::<Object>::construct_move);

impl TracedReferenceBase {
    /// If non-empty, destroy the underlying storage cell. |IsEmpty| will return
    /// true after this call.
    #[inline(always)]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).base.is_empty() {
            return;
        }
        dispose_traced_reference(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase));
        Self::set_slot_thread_safe(this, std::ptr::null_mut::<usize>(), MEMORY_ORDER_RELAXED);
    }
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn eq(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool {
    HandleHelper::equal_handles_traced_reference_base(lhs, rhs)
}

#[cfg(feature = "unittests")]
#[inline(always)]
pub unsafe fn ne(lhs: TracedReferenceBase, rhs: *const TracedReferenceBase) -> bool { !eq(lhs, rhs) }

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_traced_handle.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
