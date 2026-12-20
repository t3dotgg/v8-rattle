// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/shared-object-conveyor-handles.cc, src/handles/shared-object-conveyor-handles.h

use crate::include::v8_maybe::Dtor;
use crate::lib::memory::{ConstructWithIsolate, default_delete, unique_ptr};
use crate::lib::vector::VectorHeapObjectHandle;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::tagged::TaggedHeapObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_shared, src::objects::tagged::TaggedObject};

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
    pub persistent_handles: unique_ptr<PersistentHandles, default_delete<PersistentHandles>>,
    pub shared_objects: VectorHeapObjectHandle,
}

impl SharedObjectConveyorHandles {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorHeapObjectHandle::destroy(&raw mut (*this).shared_objects);
        unique_ptr::<PersistentHandles, default_delete<PersistentHandles>>::destroy_2::<()>(
            &raw mut (*this).persistent_handles,
        );
    }
}

rt::forward!(SharedObjectConveyorHandles as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl SharedObjectConveyorHandles {
    #[inline]
    // DCHECK(HasPersisted(object_id));
    pub unsafe fn get_persisted(this: *const Self, object_id: u32) -> TaggedHeapObject {
        (*VectorHeapObjectHandle::index(&raw const (*this).shared_objects, object_id as usize)).deref_heap_object()
    }

    /// TODO(v8:12547): Currently the shared isolate owns all the conveyors. Change
    /// the owner to the main isolate once the shared isolate is removed.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).persistent_handles = Isolate::new_persistent_handles(Isolate::shared_space_isolate(isolate));
        (*this).shared_objects = VectorHeapObjectHandle::new();
    }
}

rt::forward!(SharedObjectConveyorHandles as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl SharedObjectConveyorHandles {
    pub unsafe fn persist(this: *mut Self, shared_object: TaggedHeapObject) -> u32 {
        rt::dcheck!(is_shared(TaggedObject::from_tagged_impl(shared_object.base)));
        let id = VectorHeapObjectHandle::size(&raw const (*this).shared_objects) as u32;
        VectorHeapObjectHandle::push_back(
            &raw mut (*this).shared_objects,
            PersistentHandles::new_handle_heap_object((*this).persistent_handles.arrow(), shared_object),
        );
        id
    }
}
