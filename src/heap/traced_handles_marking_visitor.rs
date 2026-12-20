// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/traced-handles-marking-visitor.cc, src/heap/traced-handles-marking-visitor.h

use crate::lib::memory::{ConstructWithHeapMut, Delete};
use crate::lib::optional::optional;
use crate::src::handles::traced_handles::{ConservativeTracedHandlesNodeScanner, MarkMode, TracedHandles};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::{MarkingHelper, WorklistTarget};
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};

/// Marking visitor for conservatively marking handles creates through
/// `TracedHandles`. The visitor assumes that pointers (on stack, or
/// conservatively scanned on-heap) may point into traced handle nodes which
/// requires them to be kept alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesMarkingVisitor {
    pub base: StackVisitor,
    pub heap: *mut Heap,
    pub marking_state: *mut MarkingState,
    pub local_marking_worklist: *mut MarkingWorklistsLocal,
    pub scanner: ConservativeTracedHandlesNodeScanner,
    pub mark_mode: MarkMode,
}

impl ConservativeTracedHandlesMarkingVisitor {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ConservativeTracedHandlesMarkingVisitorVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ConservativeTracedHandlesNodeScanner::destroy(&raw mut (*this).scanner);
        StackVisitor::destroy(this as *mut StackVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor),
    pub delete: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor),
    pub visit_pointer: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor, *const rt::c_void),
}

pub static CONSERVATIVE_TRACED_HANDLES_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracedHandlesMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracedHandlesMarkingVisitorVtable {
        destroy: ConservativeTracedHandlesMarkingVisitor::destroy,
        delete: |p0| unsafe {
            ConservativeTracedHandlesMarkingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointer: ConservativeTracedHandlesMarkingVisitor::visit_pointer,
    },
},));

rt::forward!(ConservativeTracedHandlesMarkingVisitor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ConservativeTracedHandlesMarkingVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        local_marking_worklist: *mut MarkingWorklistsLocal,
        collection_type: CollectionType,
    ) {
        *(this as *mut StackVisitor) = StackVisitor::new();
        (*this).base.vptr = rt::table!(CONSERVATIVE_TRACED_HANDLES_MARKING_VISITOR_VTABLE);
        (*this).heap = heap;
        (*this).marking_state = Heap::marking_state((*this).heap);
        (*this).local_marking_worklist = local_marking_worklist;
        ConservativeTracedHandlesNodeScanner::construct(&raw mut (*this).scanner, Heap::isolate(heap));
        (*this).mark_mode =
            if matches!(collection_type, CollectionType::Minor) { MarkMode::OnlyYoung } else { MarkMode::All };
    }
}

rt::forward!(ConservativeTracedHandlesMarkingVisitor as ConstructWithHeapMut<Heap, *mut MarkingWorklistsLocal, CollectionType>: construct(this: *mut Self, heap: *mut Heap, local_marking_worklist: *mut MarkingWorklistsLocal, collection_type: CollectionType) = Self::construct);

impl ConservativeTracedHandlesMarkingVisitor {
    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        let node = ConservativeTracedHandlesNodeScanner::try_find_node(&raw const (*this).scanner, address);
        if !node.is_null() {
            let object = TracedHandles::mark_conservatively(node, (*this).mark_mode);
            if !is_heap_object(object) {
                // The embedder is not aware of whether numbers are materialized as heap
                // objects are just passed around as Smis. This branch also filters out
                // intentionally passed `Smi::zero()` that indicate that there's no
                // object to mark.
                return;
            }
            let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
            let target_worklist = MarkingHelper::should_mark_object((*this).heap, heap_object);
            if target_worklist.to_bool() {
                MarkingHelper::try_mark_and_push(
                    (*this).heap,
                    (*this).local_marking_worklist,
                    (*this).marking_state,
                    *optional::<WorklistTarget>::value(&raw const target_worklist),
                    heap_object,
                );
            }
        }
    }
}
