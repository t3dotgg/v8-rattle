// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::{HeapObject, is_weak_cell};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::name::Symbol;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{Union, Union3};
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;

impl WeakCell {
    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn nullify_isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: impl Fn(TaggedHeapObject, CompressedObjectSlot, TaggedObject) + Copy,
    ) {
        // This method is only ever called during GC atomic pause. It is safe to use
        // `SKIP_WRITE_BARRIER_FOR_GC` since any needed barriers will be handled by
        // `gc_notify_updated_slot`.
        // Remove from the WeakCell from the "active_cells" list of its
        // JSFinalizationRegistry and insert it into the "cleared_cells" list. This is
        // only called for WeakCells which haven't been unregistered yet, so they will
        // be in the active_cells list. (The caller must guard against calling this
        // for unregistered WeakCells by checking that the target is not undefined.)
        Self::set_target(
            this,
            <TaggedUnion<Union3<Symbol, JSReceiver, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<
            Tagged<JSFinalizationRegistry>,
            Tagged<JSFinalizationRegistry>,
            JSFinalizationRegistry,
            JSFinalizationRegistry,
        >(Self::finalization_registry(this));
        if is_weak_cell(Self::prev(this).base) {
            let prev_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::prev(this),
            );
            Self::set_next(prev_cell.arrow(), Self::next(this), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot(
                prev_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*prev_cell.arrow()).next
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                TaggedObject::from_tagged_impl(Self::next(this).base.base),
            );
        } else {
            JSFinalizationRegistry::set_active_cells(
                fr.arrow(),
                Self::next(this),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
            gc_notify_updated_slot(
                fr.base,
                HeapObject::raw_field(
                    fr.arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, active_cells) as i32,
                ),
                TaggedObject::from_tagged_impl(Self::next(this).base.base),
            );
        }
        if is_weak_cell(Self::next(this).base) {
            let next_cell = cast::<TaggedUnion<Union<Self, Undefined>>, Tagged<Self>, Self, Union<Self, Undefined>>(
                Self::next(this),
            );
            Self::set_prev(next_cell.arrow(), Self::prev(this), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot(
                next_cell.base,
                CompressedObjectSlot::from_tagged_impl(
                    &raw mut (*next_cell.arrow()).prev
                        as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
                ),
                TaggedObject::from_tagged_impl(Self::prev(this).base.base),
            );
        }
        Self::set_prev(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_read_only::<Undefined>(
                ReadOnlyRoots::from_isolate(isolate).undefined_value(),
            ),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let cleared_head = <TaggedUnion<Union<Undefined, Self>>>::from_tagged_union_2::<Union<Self, Undefined>>(
            JSFinalizationRegistry::cleared_cells(fr.arrow()),
        );
        if is_weak_cell(cleared_head.base) {
            let cleared_head_cell =
                cast::<TaggedUnion<Union<Undefined, Self>>, Tagged<Self>, Self, Union<Undefined, Self>>(cleared_head);
            Self::set_prev(
                cleared_head_cell.arrow(),
                <TaggedUnion<Union<Self, Undefined>>>::from_tagged::<Self>(<Tagged<Self>>::from_ptr(this)),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
        }
        Self::set_next(
            this,
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged_union_2::<Union<Undefined, Self>>(cleared_head),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
        gc_notify_updated_slot(
            TaggedHeapObject::from_heap_object(this as *const HeapObject),
            CompressedObjectSlot::from_tagged_impl(
                &raw mut (*this).next as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            TaggedObject::from_tagged_impl(Self::next(this).base.base),
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.arrow(),
            <TaggedUnion<Union<Self, Undefined>>>::from_tagged::<Self>(<Tagged<Self>>::from_ptr(this)),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
    }
}
