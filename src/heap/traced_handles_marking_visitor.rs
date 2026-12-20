// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/traced-handles-marking-visitor.cc, src/heap/traced-handles-marking-visitor.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::handles::traced_handles::{
    ConservativeTracedHandlesNodeScanner, TracedHandles, TracedHandles_MarkMode, traced_handles_mark_mode,
};
use crate::src::heap::base::stack::StackVisitor;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, collection_type};
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::object_predicates::IsHeapObject;

impl ConservativeTracedHandlesMarkingVisitor {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        local_marking_worklist: *mut MarkingWorklists_Local,
        collection_type: CollectionType,
    ) {
        *(this as *mut StackVisitor) = StackVisitor::new();
        (*this).base.vptr = &raw const ConservativeTracedHandlesMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).marking_state_ = Heap::marking_state((*this).heap_);
        (*this).local_marking_worklist_ = local_marking_worklist;
        ConservativeTracedHandlesNodeScanner::ctor(&raw mut (*this).scanner_, Heap::isolate(heap));
        (*this).mark_mode_ = if collection_type == collection_type::kMinor {
            traced_handles_mark_mode::kOnlyYoung
        } else {
            traced_handles_mark_mode::kAll
        };
    }

    pub unsafe fn VisitPointer(this: *mut Self, address: *const rt::c_void) {
        let node = ConservativeTracedHandlesNodeScanner::TryFindNode(&raw const (*this).scanner_, address);
        if !node.is_null() {
            let object = TracedHandles::MarkConservatively(node, (*this).mark_mode_);
            if !IsHeapObject(object) {
                // The embedder is not aware of whether numbers are materialized as heap
                // objects are just passed around as Smis. This branch also filters out
                // intentionally passed `Smi::zero()` that indicate that there's no
                // object to mark.
                return;
            }
            let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
            let target_worklist = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
            if target_worklist.__Cr_to_bool_const_b2e93() {
                MarkingHelper::TryMarkAndPush_MarkingState(
                    (*this).heap_,
                    (*this).local_marking_worklist_,
                    (*this).marking_state_,
                    *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const target_worklist),
                    heap_object,
                );
            }
        }
    }
}

/// Marking visitor for conservatively marking handles creates through
/// `TracedHandles`. The visitor assumes that pointers (on stack, or
/// conservatively scanned on-heap) may point into traced handle nodes which
/// requires them to be kept alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesMarkingVisitor {
    pub base: StackVisitor,
    pub heap_: *mut Heap,
    pub marking_state_: *mut MarkingState,
    pub local_marking_worklist_: *mut MarkingWorklists_Local,
    pub scanner_: ConservativeTracedHandlesNodeScanner,
    pub mark_mode_: TracedHandles_MarkMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracedHandlesMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor),
    pub delete: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor),
    pub VisitPointer: unsafe fn(*mut ConservativeTracedHandlesMarkingVisitor, *const rt::c_void),
}

pub static ConservativeTracedHandlesMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<ConservativeTracedHandlesMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConservativeTracedHandlesMarkingVisitor_vtable {
        destroy: ConservativeTracedHandlesMarkingVisitor::dtor,
        delete: |p0| unsafe {
            ConservativeTracedHandlesMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitPointer: ConservativeTracedHandlesMarkingVisitor::VisitPointer,
    },
},));

impl ConservativeTracedHandlesMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConservativeTracedHandlesNodeScanner::dtor(&raw mut (*this).scanner_);
        StackVisitor::dtor(this as *mut StackVisitor);
    }
}
