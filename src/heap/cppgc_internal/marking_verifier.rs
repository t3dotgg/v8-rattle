// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-verifier.cc, src/heap/cppgc-internal/marking-verifier.h

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional_2;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::heap::base::stack::{StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, VisitorFactory};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne_2, raw_hash_set_2};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationState {
    pub parent: Ptr<HeapObjectHeader>,
}

impl VerificationState {
    #[inline]
    pub unsafe fn new() -> Self { Self { parent: Ptr::null() } }

    #[inline]
    pub unsafe fn set_current_parent(&self, header: Ptr<HeapObjectHeader>) { self.m().parent = header; }

    /// No parent means parent was on stack.
    #[inline]
    pub unsafe fn is_parent_on_stack(self) -> bool { self.parent.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierBase {
    pub base_conservative_tracing_visitor: ConservativeTracingVisitor,
    pub base_stack_visitor: StackVisitor,
    pub verification_state: Ptr<VerificationState>,
    pub visitor: unique_ptr<Visitor, default_delete<Visitor>>,
    pub in_construction_objects_heap: FlatHashSetHeapObjectHeader,
    pub in_construction_objects_stack: FlatHashSetHeapObjectHeader,
    pub in_construction_objects: Ptr<FlatHashSetHeapObjectHeader>,
    pub verifier_found_marked_bytes: usize,
    pub verifier_found_marked_bytes_are_exact: bool,
    pub collection_type: CollectionType,
    pub verifier_found_marked_bytes_in_pages: usize,
}

rt::derives!(MarkingVerifierBase, base_conservative_tracing_visitor: ConservativeTracingVisitor);

impl MarkingVerifierBase {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MARKING_VERIFIER_BASE_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(MARKING_VERIFIER_BASE_VTABLE, 1));
        self.in_construction_objects_stack.destroy();
        self.in_construction_objects_heap.destroy();
        self.visitor.destroy::<(), (), (), ()>();
        rt::base_after!(self.p(), ConservativeTracingVisitor, StackVisitor).destroy();
        ConservativeTracingVisitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierBaseVtable {
    pub destroy: unsafe fn(*mut MarkingVerifierBase),
    pub delete: unsafe fn(*mut MarkingVerifierBase),
    pub trace_conservatively_if_needed: unsafe fn(*mut MarkingVerifierBase, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut MarkingVerifierBase, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut MarkingVerifierBase,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut MarkingVerifierBase, *const rt::c_void),
}

pub static MARKING_VERIFIER_BASE_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierBaseVtable>,
    rt::VTable<StackVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkingVerifierBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).trace_conservatively_if_needed(Ptr::new(p1))
            },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                (*p0).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
            visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MarkingVerifierBase, base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    .cast::<MarkingVerifierBase>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    .cast::<MarkingVerifierBase>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    .cast::<MarkingVerifierBase>()
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifier {
    pub base: MarkingVerifierBase,
    pub state: VerificationState,
}

rt::derives!(MarkingVerifier, base: MarkingVerifierBase);

impl MarkingVerifier {
    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierVtable {
    pub destroy: unsafe fn(*mut MarkingVerifier),
    pub delete: unsafe fn(*mut MarkingVerifier),
    pub trace_conservatively_if_needed: unsafe fn(*mut MarkingVerifier, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut MarkingVerifier, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut MarkingVerifier,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut MarkingVerifier, *const rt::c_void),
}

impl rt::Destroy for MarkingVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingVerifier) { MarkingVerifier::destroy(&*this) }
}

pub static MARKING_VERIFIER_VTABLE: rt::Const<(rt::VTable<MarkingVerifierVtable>, rt::VTable<StackVisitorVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: MarkingVerifierVtable {
                destroy: |p0| unsafe { (*p0).destroy() },
                delete: |p0| unsafe {
                    (*p0).destroy();
                    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
                },
                trace_conservatively_if_needed: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut ConservativeTracingVisitor).trace_conservatively_if_needed(Ptr::new(p1))
                },
                visit_fully_constructed_conservatively: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut ConservativeTracingVisitor).visit_fully_constructed_conservatively(Ptr::new(p1))
                },
                visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                    Ptr::new(p0 as *mut MarkingVerifierBase).visit_in_construction_conservatively(Ptr::new(p1), p2)
                },
                visit_pointer: |p0, p1| unsafe { Ptr::new(p0 as *mut MarkingVerifierBase).visit_pointer(Ptr::new(p1)) },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MarkingVerifier, base.base_stack_visitor) as isize),
            type_info: ptr::null(),
            slots: StackVisitorVtable {
                destroy: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVerifier, base.base_stack_visitor))
                        .cast::<MarkingVerifier>()
                        .destroy()
                },
                delete: |p0| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVerifier, base.base_stack_visitor))
                        .cast::<MarkingVerifier>()
                        .destroy();
                    rt::operator_delete(
                        Ptr::new(p0 as *mut u8)
                            .sub(offset_of!(MarkingVerifier, base.base_stack_visitor))
                            .cast::<rt::c_void>(),
                    );
                },
                visit_pointer: |p0, p1| unsafe {
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                        .cast::<MarkingVerifierBase>()
                        .visit_pointer(Ptr::new(p1))
                },
            },
        },
    ));

impl VerificationState {
    pub unsafe fn verify_marked(&self, base_object_payload: Ptr<rt::c_void>) {
        let child_header = HeapObjectHeader::from_object(base_object_payload);
        if !child_header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            v8_fatal(
                c"MarkingVerifier: Encountered unmarked object.\n#\n# Hint:\n#   %s (%p)\n#     \\-> %s (%p)".p(),
                rt::va!(
                    if !self.parent.is_null() {
                        self.parent
                            .get_name_with_heap_object_name(HeapObjectNameForUnnamedObject::UseClassNameIfSupported)
                            .value
                    } else {
                        c"Stack".p()
                    },
                    if !self.parent.is_null() { self.parent.object_start() } else { Ptr::<u8>::null() },
                    child_header
                        .get_name_with_heap_object_name(HeapObjectNameForUnnamedObject::UseClassNameIfSupported)
                        .value,
                    child_header.object_start()
                ),
            );
        }
    }
}

impl MarkingVerifierBase {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        collection_type: CollectionType,
        verification_state: Ptr<VerificationState>,
        mut visitor: unique_ptr<Visitor, default_delete<Visitor>>,
    ) {
        let _visitor = rt::guard(visitor.p());
        ConservativeTracingVisitor::construct(self, heap, heap.page_backend_mut(), visitor.deref());
        *rt::base_after!(self.p(), ConservativeTracingVisitor, StackVisitor).m() = StackVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(MARKING_VERIFIER_BASE_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(MARKING_VERIFIER_BASE_VTABLE, 1));
        self.m().verification_state = verification_state;
        self.m().visitor = unique_ptr::new_move(visitor.p());
        self.m().in_construction_objects_heap = FlatHashSetHeapObjectHeader::new();
        self.m().in_construction_objects_stack = FlatHashSetHeapObjectHeader::new();
        self.m().in_construction_objects = self.in_construction_objects_heap.p();
        self.m().verifier_found_marked_bytes = 0;
        self.m().verifier_found_marked_bytes_are_exact = true;
        self.m().collection_type = collection_type;
        self.m().verifier_found_marked_bytes_in_pages = 0;
    }

    pub unsafe fn run(&self, stack_state: EmbedderStackState, expected_marked_bytes: optional_2<usize>) {
        self.p().cast::<HeapVisitor<Self>>().traverse_marking_verifier_base(self.heap.raw_heap_mut());
        if expected_marked_bytes.to_bool() && self.verifier_found_marked_bytes_are_exact {
            // Report differences in marked objects, if possible.
            if *expected_marked_bytes.value_mut() != self.verifier_found_marked_bytes
                && !matches!(self.collection_type, CollectionType::Minor)
            {
                self.report_differences(*expected_marked_bytes.value_mut());
            }
            check_eq!(
                *expected_marked_bytes.value_mut(),
                self.verifier_found_marked_bytes,
                c"expected_marked_bytes.value() == verifier_found_marked_bytes_"
            );
            // Minor GCs use sticky markbits and as such cannot expect that the marked
            // bytes on pages match the marked bytes accumulated by the marker.
            if !matches!(self.collection_type, CollectionType::Minor) {
                check_eq!(
                    *expected_marked_bytes.value_mut(),
                    self.verifier_found_marked_bytes_in_pages,
                    c"expected_marked_bytes.value() == verifier_found_marked_bytes_in_pages_"
                );
            }
        }
    }

    pub unsafe fn visit_in_construction_conservatively(
        &self,
        header: Ptr<HeapObjectHeader>,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        if ne_2(
            Ptr::to(&mut raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::find_mut::<
                Ptr<HeapObjectHeader>,
                Ptr<HeapObjectHeader>,
                HashEqHash<Ptr<HeapObjectHeader>>,
            >(&*self.in_construction_objects, Ptr::to(&mut { header }))),
            Ptr::to(&mut raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::end_mut::<Ptr<HeapObjectHeader>>(
                &*self.in_construction_objects,
            )),
        ) {
            return;
        }
        raw_hash_set_2::<FlatHashSetPolicy<Ptr<HeapObjectHeader>>>::insert_0::<Ptr<HeapObjectHeader>, ()>(
            &*self.in_construction_objects,
            Ptr::to(&mut { header }),
        );
        // Stack case: Parent is stack and this is merely ensuring that the object
        // itself is marked. If the object is marked, then it is being processed by
        // the on-heap phase.
        if self.verification_state.is_parent_on_stack() {
            self.verification_state.verify_marked(header.object_start().cast());
            return;
        }
        // Heap case: Dispatching parent object that must be marked (pre-condition).
        check!(header.is_marked::<{ AccessMode::NonAtomic as u8 }>(), c"header.IsMarked()");
        rt::known(callback)(self.p().raw() as *mut ConservativeTracingVisitor, header.raw());
    }

    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) {
        // Entry point for stack walk. The conservative visitor dispatches as follows:
        // - Fully constructed objects: Visit()
        // - Objects in construction: visit_in_construction_conservatively()
        self.trace_conservatively_if_needed(address);
    }

    pub unsafe fn visit_normal_page(&self, page: Ptr<NormalPage>) -> bool {
        let v = page.marked_bytes();
        self.m().verifier_found_marked_bytes_in_pages = self.verifier_found_marked_bytes_in_pages.wrapping_add(v);
        // Continue visitation.
        false
    }

    pub unsafe fn visit_large_page(&self, page: Ptr<LargePage>) -> bool {
        let v = page.marked_bytes();
        self.m().verifier_found_marked_bytes_in_pages = self.verifier_found_marked_bytes_in_pages.wrapping_add(v);
        // Continue visitation.
        false
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        // Verify only non-free marked objects.
        if !header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        // DCHECK(!header.is_free());
        if matches!(self.collection_type, CollectionType::Minor) {
            CagedHeap::instance();
            let age = CagedHeapLocalData::get()
                .age_table
                .get_age(CagedHeap::offset_from_address(header.object_start().cast()));
            if matches!(age, AgeTableAge::Old) {
                // Do not verify old objects.
                return true;
            } else if matches!(age, AgeTableAge::Mixed) {
                // If the age is not known, the marked bytes may not be exact as possibly
                // old objects are verified as well.
                self.m().verifier_found_marked_bytes_are_exact = false;
            }
            // Verify young and unknown objects.
        }
        self.verification_state.set_current_parent(header);
        if !header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            header.trace_impl::<{ AccessMode::NonAtomic as u8 }>(self.visitor.get());
        } else {
            // Dispatches to conservative tracing implementation.
            self.trace_conservatively_if_needed_heap_object_header(header);
        }
        {
            let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            t.construct(header);
            let v = t.size().wrapping_add(size_of::<HeapObjectHeader>());
            self.m().verifier_found_marked_bytes = self.verifier_found_marked_bytes.wrapping_add(v);
        }
        self.verification_state.set_current_parent(Ptr::null());
        true
    }

    pub unsafe fn report_differences(&self, expected_marked_bytes: usize) {
        OS::print_error(c"\n<--- Mismatch in marking verifier --->\n".p(), rt::va!());
        OS::print_error(
            c"Marked bytes: expected %zu vs. verifier found %zu, difference %zd\n".p(),
            rt::va!(
                expected_marked_bytes,
                self.verifier_found_marked_bytes,
                expected_marked_bytes.wrapping_sub(self.verifier_found_marked_bytes)
            ),
        );
        OS::print_error(c"A list of pages with possibly mismatched marked objects follows.\n".p(), rt::va!());
        let range = self.heap.raw_heap_mut();
        for space in rt::each(range.begin().__i, range.end().__i) {
            let range_2 = (*space).deref();
            for page in rt::values(range_2.begin_mut().__i, range_2.end_mut().__i) {
                let mut marked_bytes_on_page: usize = 0;
                if page.is_large() {
                    let large_page = LargePage::from_mut(page);
                    let header = large_page.object_header();
                    if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
                        let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
                        marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                            ({
                                t.construct(header);
                                t.p()
                            })
                            .size()
                            .wrapping_add(size_of::<HeapObjectHeader>()),
                        );
                    }
                    if marked_bytes_on_page == large_page.marked_bytes() {
                        continue;
                    }
                    self.report_large_page(large_page, marked_bytes_on_page);
                    self.report_heap_object_header(header);
                } else {
                    let normal_page = NormalPage::from_mut(page);
                    let begin = normal_page.begin();
                    let end = normal_page.end();
                    while begin.ne(end) {
                        let header = begin.deref();
                        if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
                            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
                            marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                                ({
                                    t.construct(header);
                                    t.p()
                                })
                                .size()
                                .wrapping_add(size_of::<HeapObjectHeader>()),
                            );
                        }
                        begin.inc();
                    }
                    if marked_bytes_on_page == normal_page.marked_bytes() {
                        continue;
                    }
                    self.report_normal_page(normal_page, marked_bytes_on_page);
                    let begin_2 = normal_page.begin();
                    let end_2 = normal_page.end();
                    while begin_2.ne(end_2) {
                        let header = begin_2.deref();
                        self.report_heap_object_header(header);
                        begin_2.inc();
                    }
                }
            }
        }
    }

    pub unsafe fn report_normal_page(&self, page: Ptr<NormalPage>, marked_bytes_on_page: usize) {
        OS::print_error(
            c"\nNormal page in space %zu:\nMarked bytes: expected %zu vs. verifier found %zu, difference %zd\n".p(),
            rt::va!(
                page.space().index(),
                page.marked_bytes(),
                marked_bytes_on_page,
                page.marked_bytes().wrapping_sub(marked_bytes_on_page)
            ),
        );
    }

    pub unsafe fn report_large_page(&self, page: Ptr<LargePage>, marked_bytes_on_page: usize) {
        OS::print_error(
            c"\nLarge page in space %zu:\nMarked bytes: expected %zu vs. verifier found %zu, difference %zd\n".p(),
            rt::va!(
                page.space().index(),
                page.marked_bytes(),
                marked_bytes_on_page,
                page.marked_bytes().wrapping_sub(marked_bytes_on_page)
            ),
        );
    }

    pub unsafe fn report_heap_object_header(&self, header: Ptr<HeapObjectHeader>) {
        let name: Ptr<i8> = if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            c"free space".p()
        } else {
            header.get_name_with_heap_object_name(HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value
        };
        OS::print_error(
            c"- %s at %p, size %zu, %s\n".p(),
            rt::va!(
                name,
                header.object_start(),
                header.object_size::<{ AccessMode::NonAtomic as u8 }>(),
                if header.is_marked::<{ AccessMode::NonAtomic as u8 }>() { c"marked".p() } else { c"unmarked".p() }
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationVisitor {
    pub base: Visitor,
    pub state: Ptr<VerificationState>,
}

rt::derives!(VerificationVisitor, base: Visitor);

impl VerificationVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<VerificationVisitorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Visitor::destroy(self); }

    #[inline]
    pub unsafe fn new(state: Ptr<VerificationState>) -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::create_key()), state };
        this.vptr = Ptr::new(rt::table!(VERIFICATION_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit(&self, p1: Ptr<rt::c_void>, desc: TraceDescriptor) {
        self.state.verify_marked(desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        p1: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: Ptr<rt::c_void>,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        self.state.verify_marked(desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        object: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        if object.is_null() {
            return;
        }
        // Contents of weak containers are found themselves through page iteration
        // and are treated strongly, similar to how they are treated strongly when
        // found through stack scanning. The verification here only makes sure that
        // the container itself is properly marked.
        self.state.verify_marked(weak_desc.base_object_payload);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationVisitorVtable {
    pub destroy: unsafe fn(*mut VerificationVisitor),
    pub delete: unsafe fn(*mut VerificationVisitor),
    pub register_weak_callback: unsafe fn(
        *mut VerificationVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const VerificationVisitor) -> bool,
    pub visit: unsafe fn(*mut VerificationVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut VerificationVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut VerificationVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static VERIFICATION_VISITOR_VTABLE: rt::Const<(rt::VTable<VerificationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VerificationVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

impl MarkingVerifier {
    pub unsafe fn construct(&self, heap_base: Ptr<HeapBase>, collection_type: CollectionType) {
        self.m().vptr = Ptr::new(rt::table!(MARKING_VERIFIER_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(MARKING_VERIFIER_VTABLE, 1));
        MarkingVerifierBase::construct(
            self,
            heap_base,
            collection_type,
            self.state.p(),
            unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(
                    make_unique::<_, unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>>(
                        VerificationVisitor::new(self.state.p()),
                    ),
                )
                .0,
            )),
        );
        self.m().vptr = Ptr::new(rt::table!(MARKING_VERIFIER_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(MARKING_VERIFIER_VTABLE, 1));
        self.m().state = VerificationState::new();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_verifier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
