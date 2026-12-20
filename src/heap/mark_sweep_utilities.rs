// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-sweep-utilities.cc, src/heap/mark-sweep-utilities.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::GarbageCollector;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::slots::{FullObjectSlot, SlotBase_FullObjectSlot_usize_8, internal_kSlotDataSize_e5c4a};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::visitors::{Root, RootVisitor, VisitorSynchronization_SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;

// The following has to hold in order for {MarkingState::MarkBitFrom} to not
// produce invalid {kImpossibleBitPattern} in the marking bitmap by overlapping.
const _: () = assert!(Heap::kMinObjectSizeInTaggedWords >= 2);

impl ExternalStringTableCleanerVisitor {
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        let marking_state = Heap::non_atomic_marking_state((*this).heap_);
        let the_hole =
            Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new((*this).heap_).the_hole_value().base.base.base);
        let mut p = start;
        while p.base.op_lt(end.base) {
            'next: {
                let o = p.op_deref();
                if !IsHeapObject(o) {
                    break 'next;
                }
                let heap_object = Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug());
                // MinorMS doesn't update the young strings set and so it may contain
                // strings that are already in old space.
                if MarkingHelper::IsMarkedOrAlwaysLive_NonAtomicMarkingState((*this).heap_, marking_state, heap_object)
                {
                    break 'next;
                }
                // The original external string may have been internalized.
                // Set the entry to the_hole_value (as deleted). The resource is disposed by
                // the ExternalStringResourceWrapper destructor.
                p.store(the_hole);
            }
            SlotBase_FullObjectSlot_usize_8::op_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut p.base);
        }
    }
}

pub unsafe fn IsCppHeapMarkingFinished(heap: *mut Heap, local_marking_worklists: *mut MarkingWorklists_Local) -> bool {
    let cpp_heap = CppHeap::From(Heap::cpp_heap(heap)) as *const CppHeap;
    CppHeap::IsMarkingDone(cpp_heap) && MarkingWorklists_Local::IsWrapperEmpty(local_marking_worklists)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTableCleanerVisitor {
    pub base: RootVisitor,
    pub heap_: *mut Heap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTableCleanerVisitor_vtable {
    pub destroy: unsafe fn(*mut ExternalStringTableCleanerVisitor),
    pub delete: unsafe fn(*mut ExternalStringTableCleanerVisitor),
    pub VisitRootPointers: unsafe fn(*mut ExternalStringTableCleanerVisitor, Root, *const i8, usize, usize),
    pub VisitRootPointer: unsafe fn(*mut ExternalStringTableCleanerVisitor, Root, *const i8, usize),
    pub VisitCompressedRootPointers: unsafe fn(*mut ExternalStringTableCleanerVisitor, Root, *const i8, usize, usize),
    pub VisitRunningCode: unsafe fn(*mut ExternalStringTableCleanerVisitor, usize, usize),
    pub Synchronize: unsafe fn(*mut ExternalStringTableCleanerVisitor, VisitorSynchronization_SyncTag),
    pub collector: unsafe fn(*const ExternalStringTableCleanerVisitor) -> GarbageCollector,
}

pub static ExternalStringTableCleanerVisitor_VTABLE: rt::Const<
    (rt::VTable<ExternalStringTableCleanerVisitor_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ExternalStringTableCleanerVisitor_vtable {
        destroy: ExternalStringTableCleanerVisitor::dtor,
        delete: |p0| unsafe {
            ExternalStringTableCleanerVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
            ExternalStringTableCleanerVisitor::VisitRootPointers(p0, p1, p2, rt::same_bytes(p3), rt::same_bytes(p4))
        },
        VisitRootPointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRootPointer(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::VisitCompressedRootPointers(
                p0 as *mut RootVisitor,
                p1,
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        VisitRunningCode: |p0, p1, p2| unsafe {
            RootVisitor::VisitRunningCode(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0 as *mut RootVisitor, p1) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) },
    },
},));

impl ExternalStringTableCleanerVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap_: heap };
        this.base.vptr = &raw const ExternalStringTableCleanerVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}
