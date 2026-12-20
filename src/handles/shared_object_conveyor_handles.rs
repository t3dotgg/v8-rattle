// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/shared-object-conveyor-handles.cc, src/handles/shared-object-conveyor-handles.h

use crate::lib::__memory::unique_ptr::unique_ptr_PersistentHandles;
use crate::lib::__vector::vector::vector_Handle_HeapObject;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::persistent_handles::PersistentHandles;
use crate::src::objects::tagged::Tagged_HeapObject;

impl SharedObjectConveyorHandles {
    /// TODO(v8:12547): Currently the shared isolate owns all the conveyors. Change
    /// the owner to the main isolate once the shared isolate is removed.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).persistent_handles_ = Isolate::NewPersistentHandles(Isolate::shared_space_isolate(isolate));
        (*this).shared_objects_ = vector_Handle_HeapObject::new();
    }

    pub unsafe fn Persist(this: *mut Self, shared_object: Tagged_HeapObject) -> u32 {
        let id = vector_Handle_HeapObject::size(&raw const (*this).shared_objects_) as u32;
        vector_Handle_HeapObject::__Cr_push_back_T_780bf(
            &raw mut (*this).shared_objects_,
            PersistentHandles::NewHandle_HeapObject((*this).persistent_handles_.op_arrow(), shared_object),
        );
        id
    }
}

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
    pub persistent_handles_: unique_ptr_PersistentHandles,
    pub shared_objects_: vector_Handle_HeapObject,
}

impl SharedObjectConveyorHandles {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Handle_HeapObject::__Cr_dtor_6810b(&raw mut (*this).shared_objects_);
        unique_ptr_PersistentHandles::__Cr_dtor_6d1e6(&raw mut (*this).persistent_handles_);
    }

    #[inline]
    pub unsafe fn GetPersisted(this: *const Self, object_id: u32) -> Tagged_HeapObject {
        (*vector_Handle_HeapObject::op_index_const(&raw const (*this).shared_objects_, object_id as usize))
            .internal_op_deref_const_34859()
    }
}
