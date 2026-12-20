// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/explicit-management.h

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::explicit_management::ExplicitManagementImpl;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeSampledObject;
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{Large, Small};

// *
// Informs the garbage collector that `object` can be immediately reclaimed. The
// destructor may not be invoked immediately but only on next garbage
// collection.
//
// It is up to the embedder to guarantee that no other object holds a reference
// to `object` after calling `FreeUnreferencedObject()`. In case such a
// reference exists, it's use results in a use-after-free.
//
// To aid in using the API, `FreeUnreferencedObject()` may be called from
// destructors on objects that would be reclaimed in the same garbage collection
// cycle.
//
// \param heap_handle The corresponding heap.
// \param object Reference to an object that is of type `GarbageCollected` and
//  should be immediately reclaimed.
pub unsafe fn FreeUnreferencedObject_DynamicallySized(heap_handle: *mut HeapHandle, object: *mut DynamicallySized) {
    ExplicitManagementImpl::FreeUnreferencedObject(heap_handle, object as *mut rt::c_void);
}

pub unsafe fn FreeUnreferencedObject_LargeSampledObject(heap_handle: *mut HeapHandle, object: *mut LargeSampledObject) {
    ExplicitManagementImpl::FreeUnreferencedObject(heap_handle, object as *mut rt::c_void);
}

pub unsafe fn FreeUnreferencedObject_Large(heap_handle: *mut HeapHandle, object: *mut Large) {
    ExplicitManagementImpl::FreeUnreferencedObject(heap_handle, object as *mut rt::c_void);
}

pub unsafe fn FreeUnreferencedObject_Small(heap_handle: *mut HeapHandle, object: *mut Small) {
    ExplicitManagementImpl::FreeUnreferencedObject(heap_handle, object as *mut rt::c_void);
}

// *
// Tries to resize `object` of type `T` with additional bytes on top of
// sizeof(T). Resizing is only useful with trailing inlined storage, see e.g.
// `MakeGarbageCollected(AllocationHandle&, AdditionalBytes)`.
//
// `Resize()` performs growing or shrinking as needed and may skip the operation
// for internal reasons, see return value.
//
// It is up to the embedder to guarantee that in case of shrinking a larger
// object down, the reclaimed area is not used anymore. Any subsequent use
// results in a use-after-free.
//
// The `object` must be live when calling `Resize()`.
//
// \param object Reference to an object that is of type `GarbageCollected` and
//  should be resized.
// \param additional_bytes Bytes in addition to sizeof(T) that the object should
//  provide.
// \returns true when the operation was successful and the result can be relied
//  on, and false otherwise.
pub unsafe fn Resize_DynamicallySized(object: *mut DynamicallySized, additional_bytes: AdditionalBytes) -> bool {
    let new_object_size: usize = size_of::<DynamicallySized>().wrapping_add(additional_bytes.value as usize);
    ExplicitManagementImpl::Resize(object as *mut rt::c_void, new_object_size)
}

pub unsafe fn Resize_Small(object: *mut Small, additional_bytes: AdditionalBytes) -> bool {
    let new_object_size: usize = size_of::<Small>().wrapping_add(additional_bytes.value as usize);
    ExplicitManagementImpl::Resize(object as *mut rt::c_void, new_object_size)
}
