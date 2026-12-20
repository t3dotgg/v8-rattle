// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/shared-object-conveyor-handles.cc, src/handles/shared-object-conveyor-handles.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::memory::UniquePtrPersistentHandles;
use crate::lib::vector::VectorHeapObjectHandleAllocator;
use crate::src::baseline::baseline_batch_compiler::Construct;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::tagged::TaggedHeapObject;

/// Wrapper around PersistentHandles that is used to convey shared objects
/// (i.e. keep them alive) from a ValueSerializer to a ValueDeserializer for APIs
/// like postMessage.
///
/// The conveyor must be allocated in an isolate that remains alive until the
/// ValueDeserializer in the receiving isolate finishes processing the message.
///
/// Each shared object gets an id that is stable across GCs.
///
/// The embedder owns the lifetime of instances of this class. See
/// v8::SharedValueConveyor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedObjectConveyorHandles {
    pub persistent_handles: UniquePtrPersistentHandles,
    pub shared_objects: VectorHeapObjectHandleAllocator,
}

impl SharedObjectConveyorHandles {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorHeapObjectHandleAllocator::destroy(&raw mut (*this).shared_objects);
        UniquePtrPersistentHandles::destroy_2::<()>(&raw mut (*this).persistent_handles);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for SharedObjectConveyorHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SharedObjectConveyorHandles::destroy(this) }
}

impl SharedObjectConveyorHandles {
    #[inline]
    pub unsafe fn get_persisted(this: *const Self, object_id: u32) -> TaggedHeapObject {
        (*VectorHeapObjectHandleAllocator::index_const(&raw const (*this).shared_objects, object_id as usize))
            .deref_heap_object()
    }

    /// TODO(v8:12547): Currently the shared isolate owns all the conveyors. Change
    /// the owner to the main isolate once the shared isolate is removed.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).persistent_handles = Isolate::new_persistent_handles(Isolate::shared_space_isolate(isolate));
        (*this).shared_objects = VectorHeapObjectHandleAllocator::new();
    }
}

impl Construct<Isolate> for SharedObjectConveyorHandles {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        SharedObjectConveyorHandles::construct(this, isolate)
    }
}

impl SharedObjectConveyorHandles {
    pub unsafe fn persist(this: *mut Self, shared_object: TaggedHeapObject) -> u32 {
        let id = VectorHeapObjectHandleAllocator::size(&raw const (*this).shared_objects) as u32;
        VectorHeapObjectHandleAllocator::push_back_move_move(
            &raw mut (*this).shared_objects,
            PersistentHandles::new_handle_heap_object((*this).persistent_handles.arrow(), shared_object),
        );
        id
    }
}
