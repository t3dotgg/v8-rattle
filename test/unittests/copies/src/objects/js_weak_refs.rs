// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::is_weak_cell;
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl WeakCell {
    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn nullify_isolate(
        &self,
        isolate: Ptr<Isolate>,
        gc_notify_updated_slot: impl Fn(TaggedHeapObject, CompressedObjectSlot, TaggedObject) + Copy,
    ) {
        // This method is only ever called during GC atomic pause. It is safe to use
        // `SKIP_WRITE_BARRIER_FOR_GC` since any needed barriers will be handled by
        // `gc_notify_updated_slot`.
        // DCHECK(isolate->heap()->is_in_gc());
        // DCHECK(isolate->heap()->tracer()->is_in_atomic_pause());
        // Remove from the WeakCell from the "active_cells" list of its
        // JSFinalizationRegistry and insert it into the "cleared_cells" list. This is
        // only called for WeakCells which haven't been unregistered yet, so they will
        // be in the active_cells list. (The caller must guard against calling this
        // for unregistered WeakCells by checking that the target is not undefined.)
        // DCHECK(Object::can_be_held_weakly(target()));
        self.set_target(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let fr = cast::<JSFinalizationRegistry, JSFinalizationRegistry, _, Tagged<JSFinalizationRegistry>>(
            self.finalization_registry(),
        );
        if is_weak_cell(self.prev().base) {
            // DCHECK_NE(fr->active_cells(), this);
            let prev_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.prev());
            prev_cell.set_next(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot(
                prev_cell.base,
                CompressedObjectSlot::from_tagged_impl(prev_cell.next.p().cast()),
                TaggedObject::from_tagged_impl(self.next().base.base),
            );
        } else {
            // DCHECK_EQ(fr->active_cells(), this);
            fr.set_active_cells(self.next(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot(
                fr.base,
                fr.raw_field(offset_of!(JSFinalizationRegistry, active_cells) as i32),
                TaggedObject::from_tagged_impl(self.next().base.base),
            );
        }
        if is_weak_cell(self.next().base) {
            let next_cell = cast::<Self, Union<Self, Undefined>, _, Tagged<Self>>(self.next());
            next_cell.set_prev(self.prev(), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
            gc_notify_updated_slot(
                next_cell.base,
                CompressedObjectSlot::from_tagged_impl(next_cell.prev.p().cast()),
                TaggedObject::from_tagged_impl(self.prev().base.base),
            );
        }
        self.set_prev(
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let cleared_head = <TaggedUnion<Union<Undefined, Self>>>::from_tagged_union(fr.cleared_cells());
        if is_weak_cell(cleared_head.base) {
            let cleared_head_cell = cast::<Self, Union<Undefined, Self>, _, Tagged<Self>>(cleared_head);
            cleared_head_cell.set_prev(
                TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
                WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
            );
        }
        self.set_next(TaggedUnion::from_tagged_union(cleared_head), WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC);
        gc_notify_updated_slot(
            TaggedHeapObject::from_heap_object(self.p().cast()),
            CompressedObjectSlot::from_tagged_impl(self.next.p().cast()),
            TaggedObject::from_tagged_impl(self.next().base.base),
        );
        fr.set_cleared_cells(
            TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
            WriteBarrierMode::SKIP_WRITE_BARRIER_FOR_GC,
        );
    }
}
