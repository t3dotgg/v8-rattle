// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/explicit-management.h

use crate::include::cppgc::allocation::AdditionalBytes;
use crate::include::cppgc::heap_handle::HeapHandle;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitManagementImpl {
    pub _empty: u8,
}

/// Informs the garbage collector that `object` can be immediately reclaimed. The
/// destructor may not be invoked immediately but only on next garbage
/// collection.
///
/// It is up to the embedder to guarantee that no other object holds a reference
/// to `object` after calling `free_unreferenced_object()`. In case such a
/// reference exists, it's use results in a use-after-free.
///
/// To aid in using the API, `free_unreferenced_object()` may be called from
/// destructors on objects that would be reclaimed in the same garbage collection
/// cycle.
///
/// \param heap_handle The corresponding heap.
/// \param object Reference to an object that is of type `GarbageCollected` and
///  should be immediately reclaimed.
pub unsafe fn free_unreferenced_object<T: Copy>(heap_handle: Ptr<HeapHandle>, object: Ptr<T>) {
    ExplicitManagementImpl::free_unreferenced_object(heap_handle, object.cast());
}

/// Tries to resize `object` of type `T` with additional bytes on top of
/// sizeof(T). Resizing is only useful with trailing inlined storage, see e.g.
/// `make_garbage_collected(AllocationHandle&, AdditionalBytes)`.
///
/// `Resize()` performs growing or shrinking as needed and may skip the operation
/// for internal reasons, see return value.
///
/// It is up to the embedder to guarantee that in case of shrinking a larger
/// object down, the reclaimed area is not used anymore. Any subsequent use
/// results in a use-after-free.
///
/// The `object` must be live when calling `Resize()`.
///
/// \param object Reference to an object that is of type `GarbageCollected` and
///  should be resized.
/// \param additional_bytes Bytes in addition to sizeof(T) that the object should
///  provide.
/// \returns true when the operation was successful and the result can be relied
///  on, and false otherwise.
pub unsafe fn resize<T: Copy>(object: Ptr<T>, additional_bytes: AdditionalBytes) -> bool {
    let new_object_size: usize = size_of::<T>().wrapping_add(additional_bytes.value as usize);
    ExplicitManagementImpl::resize(object.cast(), new_object_size)
}
