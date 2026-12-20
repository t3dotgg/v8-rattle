// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-consistency.h

use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::internal::write_barrier::{WriteBarrier, WriteBarrierParams, WriteBarrierType};
use crate::include::cppgc::visitor::Visitor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::Call;

/// *
/// **DO NOT USE: Use the appropriate managed types.**
///
/// Consistency helpers that aid in maintaining a consistent internal state of
/// the garbage collector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapConsistency {
    pub _empty: u8,
}

impl HeapConsistency {
    /// *
    /// Gets the required write barrier type for a specific write.
    ///
    /// \param slot Slot containing the pointer to the object. The slot itself
    ///  must reside in an object that has been allocated using
    ///  `MakeGarbageCollected()`.
    /// \param value The pointer to the object. May be an interior pointer to an
    ///  interface of the actual object.
    /// \param params Parameters that may be used for actual write barrier calls.
    ///  Only filled if return value indicates that a write barrier is needed. The
    ///  contents of the `params` are an implementation detail.
    /// \returns whether a write barrier is needed and which barrier to invoke.
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_void_void(
        slot: *const rt::c_void,
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrier::get_write_barrier_type_void(slot, value, params)
    }

    /// *
    /// Gets the required write barrier type for a specific write.
    ///
    /// \param slot Slot to some part of an object. The object must not necessarily
    /// have been allocated using `MakeGarbageCollected()` but can also live
    /// off-heap or on stack.
    /// \param params Parameters that may be used for actual write barrier calls.
    ///  Only filled if return value indicates that a write barrier is needed. The
    ///  contents of the `params` are an implementation detail.
    /// \param callback Callback returning the corresponding heap handle. The
    ///  callback is only invoked if the heap cannot otherwise be figured out. The
    ///  callback must not allocate.
    /// \returns whether a write barrier is needed and which barrier to invoke.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_void_with_callback<HeapHandleCallback: Copy>(
        slot: *const rt::c_void,
        params: *mut WriteBarrierParams,
        callback: HeapHandleCallback,
    ) -> WriteBarrierType
    where
        HeapHandleCallback: Call,
    {
        WriteBarrier::get_write_barrier_type_with_callback::<HeapHandleCallback>(slot, params, callback)
    }

    /// *
    /// Gets the required write barrier type for a specific write.
    /// This version is meant to be used in conjunction with with a marking write
    /// barrier barrier which doesn't consider the slot.
    ///
    /// \param value The pointer to the object. May be an interior pointer to an
    ///  interface of the actual object.
    /// \param params Parameters that may be used for actual write barrier calls.
    ///  Only filled if return value indicates that a write barrier is needed. The
    ///  contents of the `params` are an implementation detail.
    /// \returns whether a write barrier is needed and which barrier to invoke.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn get_write_barrier_type_void(
        value: *const rt::c_void,
        params: *mut WriteBarrierParams,
    ) -> WriteBarrierType {
        WriteBarrier::get_write_barrier_type(value, params)
    }

    /// *
    /// Conservative Dijkstra-style write barrier that processes an object if it
    /// has not yet been processed.
    ///
    /// \param params The parameters retrieved from `get_write_barrier_type()`.
    /// \param object The pointer to the object. May be an interior pointer to
    ///  an interface of the actual object.
    #[inline(always)]
    pub unsafe fn dijkstra_write_barrier(params: *const WriteBarrierParams, object: *const rt::c_void) {
        WriteBarrier::dijkstra_marking_barrier(params, object);
    }

    /// *
    /// Conservative Dijkstra-style write barrier that processes a range of
    /// elements if they have not yet been processed.
    ///
    /// \param params The parameters retrieved from `get_write_barrier_type()`.
    /// \param first_element Pointer to the first element that should be processed.
    ///  The slot itself must reside in an object that has been allocated using
    ///  `MakeGarbageCollected()`.
    /// \param element_size Size of the element in bytes.
    /// \param number_of_elements Number of elements that should be processed,
    ///  starting with `first_element`.
    /// \param trace_callback The trace callback that should be invoked for each
    ///  element if necessary.
    #[inline(always)]
    pub unsafe fn dijkstra_write_barrier_range(
        params: *const WriteBarrierParams,
        first_element: *const rt::c_void,
        element_size: usize,
        number_of_elements: usize,
        trace_callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
    ) {
        WriteBarrier::dijkstra_marking_barrier_range(
            params,
            first_element,
            element_size,
            number_of_elements,
            trace_callback,
        );
    }

    /// *
    /// Steele-style write barrier that processes an object regardless of whether
    /// or not it has already been processed.
    ///
    /// \param params The parameters retrieved from `get_write_barrier_type()`.
    /// \param object The pointer to the object which must point to an object that
    ///  has been allocated using `MakeGarbageCollected()`. Interior pointers are
    ///  not supported.
    #[inline(always)]
    pub unsafe fn steele_write_barrier(params: *const WriteBarrierParams, object: *const rt::c_void) {
        WriteBarrier::steele_marking_barrier(params, object);
    }

    /// *
    /// Generational barrier for source object that may contain outgoing pointers
    /// to objects in young generation.
    ///
    /// \param params The parameters retrieved from `get_write_barrier_type()`.
    /// \param inner_pointer Pointer to the source object.
    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn generational_barrier_for_source_object(
        params: *const WriteBarrierParams,
        inner_pointer: *const rt::c_void,
    ) {
        WriteBarrier::generational_barrier_imprecise_slot(params, inner_pointer);
    }
}

/// *
/// Disallows garbage collection finalizations. Any garbage collection triggers
/// result in a crash when in this scope.
///
/// Note that the garbage collector already covers paths that can lead to garbage
/// collections, so user code does not require checking
/// `is_garbage_collection_allowed()` before allocations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisallowGarbageCollectionScope {
    pub heap_handle: *mut HeapHandle,
}

impl rt::Destroy for DisallowGarbageCollectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisallowGarbageCollectionScope) { DisallowGarbageCollectionScope::destroy(this) }
}

/// *
/// Avoids invoking garbage collection finalizations. Already running garbage
/// collection phase are unaffected by this scope.
///
/// Should only be used temporarily as the scope has an impact on memory usage
/// and follow up garbage collections.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoGarbageCollectionScope {
    pub heap_handle: *mut HeapHandle,
}

impl rt::Destroy for NoGarbageCollectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NoGarbageCollectionScope) { NoGarbageCollectionScope::destroy(this) }
}
