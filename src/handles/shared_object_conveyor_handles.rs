// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/shared-object-conveyor-handles.cc, src/handles/shared-object-conveyor-handles.h

use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::vector::VectorHeapObjectHandle;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn destroy(&self) {
        self.shared_objects.destroy();
        self.persistent_handles.destroy::<(), (), (), ()>();
    }

    #[inline]
    // DCHECK(HasPersisted(object_id));
    pub unsafe fn get_persisted(&self, object_id: u32) -> TaggedHeapObject {
        (*self.shared_objects.index(object_id as usize)).deref_heap_object()
    }

    /// TODO(v8:12547): Currently the shared isolate owns all the conveyors. Change
    /// the owner to the main isolate once the shared isolate is removed.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().persistent_handles = isolate.shared_space_isolate().new_persistent_handles();
        self.m().shared_objects = VectorHeapObjectHandle::new();
    }

    pub unsafe fn persist(&self, shared_object: TaggedHeapObject) -> u32 {
        rt::dcheck!(is_shared(TaggedObject::from_tagged_impl(shared_object.base)));
        let id = self.shared_objects.size() as u32;
        self.shared_objects.push_back_move(self.persistent_handles.new_handle_heap_object(shared_object));
        id
    }
}
