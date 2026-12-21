// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/traced-handles-marking-visitor.cc, src/heap/traced-handles-marking-visitor.h

use std::ptr;
use crate::src::handles::traced_handles::{ConservativeTracedHandlesNodeScanner, MarkMode, TracedHandles};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

/// Marking visitor for conservatively marking handles creates through
/// `TracedHandles`. The visitor assumes that pointers (on stack, or
/// conservatively scanned on-heap) may point into traced handle nodes which
/// requires them to be kept alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesMarkingVisitor {
    pub base: StackVisitor,
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<MarkingState>,
    pub local_marking_worklist: Ptr<MarkingWorklistsLocal>,
    pub scanner: ConservativeTracedHandlesNodeScanner,
    pub mark_mode: MarkMode,
}

rt::derives!(ConservativeTracedHandlesMarkingVisitor, base: StackVisitor);

impl ConservativeTracedHandlesMarkingVisitor {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConservativeTracedHandlesMarkingVisitorVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.scanner.destroy();
        StackVisitor::destroy(self);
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
    type_info: ptr::null(),
    slots: ConservativeTracedHandlesMarkingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
    },
},));

impl ConservativeTracedHandlesMarkingVisitor {
    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        local_marking_worklist: Ptr<MarkingWorklistsLocal>,
        collection_type: CollectionType,
    ) {
        *self.p().cast::<StackVisitor>().m() = StackVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(CONSERVATIVE_TRACED_HANDLES_MARKING_VISITOR_VTABLE));
        self.m().heap = heap;
        self.m().marking_state = self.heap.marking_state();
        self.m().local_marking_worklist = local_marking_worklist;
        self.scanner.construct(heap.isolate());
        self.m().mark_mode =
            if matches!(collection_type, CollectionType::Minor) { MarkMode::OnlyYoung } else { MarkMode::All };
    }

    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) {
        let node = self.scanner.try_find_node(address);
        if !node.is_null() {
            let object = TracedHandles::mark_conservatively(node, self.mark_mode);
            if !is_heap_object(object) {
                // The embedder is not aware of whether numbers are materialized as heap
                // objects are just passed around as Smis. This branch also filters out
                // intentionally passed `Smi::zero()` that indicate that there's no
                // object to mark.
                return;
            }
            let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
            let target_worklist = MarkingHelper::should_mark_object(self.heap, heap_object);
            if target_worklist.to_bool() {
                MarkingHelper::try_mark_and_push(
                    self.heap,
                    self.local_marking_worklist,
                    self.marking_state,
                    *target_worklist.value(),
                    heap_object,
                );
            }
        }
    }
}
