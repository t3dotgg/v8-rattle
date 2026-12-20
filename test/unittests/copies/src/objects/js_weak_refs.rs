// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-weak-refs-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d1ea1};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::heap_object::{HeapObject, IsWeakCell};
use crate::src::objects::js_weak_refs::{JSFinalizationRegistry, WeakCell};
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, SKIP_WRITE_BARRIER_FOR_GC};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_Undefined_WeakCell, Tagged_Union_WeakCell_Undefined,
    internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::{Union_Symbol_JSReceiver_Undefined, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::objects::js_weak_refs_unittest::NullifyWeakCell_Lambda;
use rt::offset_of;

impl WeakCell {
    /// Nullify is called during GC and it modifies the pointers in WeakCell and
    /// JSFinalizationRegistry. Thus we need to tell the GC about the modified
    /// slots via the gc_notify_updated_slot function. The normal write barrier is
    /// not enough, since it's disabled before GC.
    #[inline]
    pub unsafe fn internal_Nullify_Lambda_Isolate_ptr_Lambda_306_76f06(
        this: *mut Self,
        isolate: *mut Isolate,
        gc_notify_updated_slot: NullifyWeakCell_Lambda,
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
            internal_Tagged_351e1::<Union_Symbol_JSReceiver_Undefined, Tagged_HeapObject>::internal_new_T_674_75701::<
                Undefined,
            >(ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value()),
            SKIP_WRITE_BARRIER,
        );
        let fr = internal_Cast_T_SourceLocation_520_d1ea1::<JSFinalizationRegistry, JSFinalizationRegistry>(
            Self::finalization_registry(this),
            SourceLocation::CurrentIfDebug(),
        );
        if IsWeakCell(Self::prev(this).base) {
            let prev_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::prev(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_next(prev_cell.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                prev_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*prev_cell.op_arrow()).next_ as *const TaggedImpl<0, u32>,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
            );
        } else {
            JSFinalizationRegistry::set_active_cells(fr.op_arrow(), Self::next(this), SKIP_WRITE_BARRIER_FOR_GC);
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                fr.base,
                HeapObject::RawField(
                    fr.op_arrow() as *const HeapObject,
                    offset_of!(JSFinalizationRegistry, active_cells_) as i32,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
            );
        }
        if IsWeakCell(Self::next(this).base) {
            let next_cell = internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<Self, Undefined>, Self>(
                Self::next(this),
                SourceLocation::CurrentIfDebug(),
            );
            Self::set_prev(next_cell.op_arrow(), Self::prev(this), SKIP_WRITE_BARRIER_FOR_GC);
            NullifyWeakCell_Lambda::call(
                &raw const gc_notify_updated_slot,
                next_cell.base,
                CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                    &raw mut (*next_cell.op_arrow()).prev_ as *const TaggedImpl<0, u32>,
                ),
                Tagged_Object::new_TaggedImpl_1_usize(Self::prev(this).base.base),
            );
        }
        Self::set_prev(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_75701::<Undefined>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let cleared_head = Tagged_Union_Undefined_WeakCell::internal_new_T_674_03053::<
            internal_Union_e13b5<Self, Undefined>,
        >(JSFinalizationRegistry::cleared_cells(fr.op_arrow()));
        if IsWeakCell(cleared_head.base) {
            let cleared_head_cell = internal_Cast_T_SourceLocation_520_31341::<
                internal_Union_e13b5<Undefined, Self>,
                Self,
            >(cleared_head, SourceLocation::CurrentIfDebug());
            Self::set_prev(
                cleared_head_cell.op_arrow(),
                Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                    Self,
                    Tagged_HeapObject,
                >::new_T(this)),
                SKIP_WRITE_BARRIER_FOR_GC,
            );
        }
        Self::set_next(
            this,
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_03053::<internal_Union_e13b5<Undefined, Self>>(
                cleared_head,
            ),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
        NullifyWeakCell_Lambda::call(
            &raw const gc_notify_updated_slot,
            Tagged_HeapObject::new_HeapObject_ptr(this as *const HeapObject),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(&raw mut (*this).next_ as *const TaggedImpl<0, u32>),
            Tagged_Object::new_TaggedImpl_1_usize(Self::next(this).base.base),
        );
        JSFinalizationRegistry::set_cleared_cells(
            fr.op_arrow(),
            Tagged_Union_WeakCell_Undefined::internal_new_T_674_418ab::<Self>(internal_Tagged_c3d49::<
                Self,
                Tagged_HeapObject,
            >::new_T(this)),
            SKIP_WRITE_BARRIER_FOR_GC,
        );
    }
}
