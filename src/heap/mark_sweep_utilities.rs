// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/mark-sweep-utilities.cc, src/heap/mark-sweep-utilities.h

use std::ptr;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::slots::{FullObjectSlot, SLOT_DATA_SIZE_USIZE, SlotBase};
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::objects::visitors::{Root, RootVisitor, SyncTag};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_external_string, src::objects::heap_object::is_thin_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTableCleanerVisitor {
    pub base: RootVisitor,
    pub heap: *mut Heap,
}

impl ExternalStringTableCleanerVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self {
        let mut this = Self { base: RootVisitor::new(), heap };
        this.base.vptr = rt::table!(EXTERNAL_STRING_TABLE_CLEANER_VISITOR_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringTableCleanerVisitorVtable {
    pub destroy: unsafe fn(*mut ExternalStringTableCleanerVisitor),
    pub delete: unsafe fn(*mut ExternalStringTableCleanerVisitor),
    pub visit_root_pointers: unsafe fn(*mut ExternalStringTableCleanerVisitor, i32, *const i8, usize, usize),
    pub visit_root_pointer: unsafe fn(*mut ExternalStringTableCleanerVisitor, i32, *const i8, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut ExternalStringTableCleanerVisitor, i32, *const i8, usize, usize),
    pub visit_running_code: unsafe fn(*mut ExternalStringTableCleanerVisitor, usize, usize),
    pub synchronize: unsafe fn(*mut ExternalStringTableCleanerVisitor, u32),
    pub collector: unsafe fn(*const ExternalStringTableCleanerVisitor) -> i32,
}

pub static EXTERNAL_STRING_TABLE_CLEANER_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ExternalStringTableCleanerVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ExternalStringTableCleanerVisitorVtable {
        destroy: ExternalStringTableCleanerVisitor::destroy,
        delete: |p0| unsafe {
            ExternalStringTableCleanerVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            ExternalStringTableCleanerVisitor::visit_root_pointers(
                p0,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_root_pointer: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root_pointer(p0 as *mut RootVisitor, Root::from_raw(p1), p2, rt::same_bytes(p3))
        },
        visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
            RootVisitor::visit_compressed_root_pointers(
                p0 as *mut RootVisitor,
                Root::from_raw(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_running_code: |p0, p1, p2| unsafe {
            RootVisitor::visit_running_code(p0 as *mut RootVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0 as *mut RootVisitor, SyncTag::from_raw(p1)) },
        collector: |p0| unsafe { RootVisitor::collector(p0 as *const RootVisitor) as i32 },
    },
},));

// The following has to hold in order for {MarkingState::MarkBitFrom} to not
// produce invalid {kImpossibleBitPattern} in the marking bitmap by overlapping.
const _: () = assert!(Heap::MIN_OBJECT_SIZE_IN_TAGGED_WORDS >= 2);

impl ExternalStringTableCleanerVisitor {
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        // Visit all HeapObject pointers in [start, end).
        rt::dcheck!(matches!(root, Root::ExternalStringsTable));
        let marking_state = Heap::non_atomic_marking_state((*this).heap);
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_heap((*this).heap).the_hole_value().base.base.base);
        let mut p = start;
        while p.base.lt(end.base) {
            'next: {
                let o = p.deref();
                if !is_heap_object(o) {
                    break 'next;
                }
                let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(o);
                // MinorMS doesn't update the young strings set and so it may contain
                // strings that are already in old space.
                if MarkingHelper::is_marked_or_always_live_non_atomic_marking_state(
                    (*this).heap,
                    marking_state,
                    heap_object,
                ) {
                    break 'next;
                }
                // The original external string may have been internalized.
                rt::dcheck!(is_external_string(o) || is_thin_string(o));
                // Set the entry to the_hole_value (as deleted). The resource is disposed by
                // the ExternalStringResourceWrapper destructor.
                p.store(the_hole);
            }
            SlotBase::inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut p.base);
        }
    }
}

pub unsafe fn is_cpp_heap_marking_finished(
    heap: *mut Heap,
    local_marking_worklists: *mut MarkingWorklistsLocal,
) -> bool {
    let cpp_heap = CppHeap::from(Heap::cpp_heap(heap)) as *const CppHeap;
    CppHeap::is_marking_done(cpp_heap) && MarkingWorklistsLocal::is_wrapper_empty(local_marking_worklists)
}
