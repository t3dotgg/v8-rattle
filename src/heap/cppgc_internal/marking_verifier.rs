// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-verifier.cc, src/heap/cppgc-internal/marking-verifier.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, AgeTableAge, CagedHeapLocalData};
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::optional::optional;
use crate::src::base::logging::{check, check_eq_3, v8_fatal};
use crate::src::base::platform::platform::OS;
use crate::src::heap::base::stack::{StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPageIteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::heap_visitor::{HeapVisitor, VisitHeapObjectHeader, VisitLargePage, VisitNormalPage};
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, VisitorFactory};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetHeapObjectHeader, FlatHashSetPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{ne, raw_hash_set_2};
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationState {
    pub parent: *const HeapObjectHeader,
}

impl VerificationState {
    #[inline]
    pub unsafe fn new() -> Self { Self { parent: std::ptr::null::<HeapObjectHeader>() } }

    #[inline]
    pub unsafe fn set_current_parent(this: *mut Self, header: *const HeapObjectHeader) { (*this).parent = header; }

    /// No parent means parent was on stack.
    #[inline]
    pub unsafe fn is_parent_on_stack(self) -> bool { self.parent.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierBase {
    pub base_conservative_tracing_visitor: ConservativeTracingVisitor,
    pub base_stack_visitor: StackVisitor,
    pub verification_state: *mut VerificationState,
    pub visitor: unique_ptr<Visitor, default_delete<Visitor>>,
    pub in_construction_objects_heap: FlatHashSetHeapObjectHeader,
    pub in_construction_objects_stack: FlatHashSetHeapObjectHeader,
    pub in_construction_objects: *mut FlatHashSetHeapObjectHeader,
    pub verifier_found_marked_bytes: usize,
    pub verifier_found_marked_bytes_are_exact: bool,
    pub collection_type: CollectionType,
    pub verifier_found_marked_bytes_in_pages: usize,
}

#[cfg(not(feature = "libv8.so"))]
impl MarkingVerifierBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE, 1);
        FlatHashSetHeapObjectHeader::destroy(&raw mut (*this).in_construction_objects_stack);
        FlatHashSetHeapObjectHeader::destroy(&raw mut (*this).in_construction_objects_heap);
        unique_ptr::<Visitor, default_delete<Visitor>>::destroy::<(), (), ()>(&raw mut (*this).visitor);
        StackVisitor::destroy(rt::base_after::<ConservativeTracingVisitor, _, _>(this));
        ConservativeTracingVisitor::destroy(this as *mut ConservativeTracingVisitor);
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
        type_info: std::ptr::null(),
        slots: MarkingVerifierBaseVtable {
            destroy: MarkingVerifierBase::destroy,
            delete: |p0| unsafe {
                MarkingVerifierBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                ConservativeTracingVisitor::trace_conservatively_if_needed(p0 as *mut ConservativeTracingVisitor, p1)
            },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                ConservativeTracingVisitor::visit_fully_constructed_conservatively(
                    p0 as *mut ConservativeTracingVisitor,
                    p1,
                )
            },
            visit_in_construction_conservatively: MarkingVerifierBase::visit_in_construction_conservatively,
            visit_pointer: MarkingVerifierBase::visit_pointer,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(MarkingVerifierBase, base_stack_visitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                MarkingVerifierBase::destroy((p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    as *mut MarkingVerifierBase)
            },
            delete: |p0| unsafe {
                MarkingVerifierBase::destroy((p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    as *mut MarkingVerifierBase);
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_stack_visitor)) as *mut rt::c_void
                );
            },
            visit_pointer: |p0, p1| unsafe {
                MarkingVerifierBase::visit_pointer(
                    (p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                        as *mut MarkingVerifierBase,
                    p1,
                )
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

impl MarkingVerifier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVerifierBase::destroy(this as *mut MarkingVerifierBase); }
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
    unsafe fn destroy(this: *mut MarkingVerifier) { MarkingVerifier::destroy(this) }
}

pub static MARKING_VERIFIER_VTABLE: rt::Const<(rt::VTable<MarkingVerifierVtable>, rt::VTable<StackVisitorVtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MarkingVerifierVtable {
                destroy: MarkingVerifier::destroy,
                delete: |p0| unsafe {
                    MarkingVerifier::destroy(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                trace_conservatively_if_needed: |p0, p1| unsafe {
                    ConservativeTracingVisitor::trace_conservatively_if_needed(
                        p0 as *mut ConservativeTracingVisitor,
                        p1,
                    )
                },
                visit_fully_constructed_conservatively: |p0, p1| unsafe {
                    ConservativeTracingVisitor::visit_fully_constructed_conservatively(
                        p0 as *mut ConservativeTracingVisitor,
                        p1,
                    )
                },
                visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                    MarkingVerifierBase::visit_in_construction_conservatively(p0 as *mut MarkingVerifierBase, p1, p2)
                },
                visit_pointer: |p0, p1| unsafe {
                    MarkingVerifierBase::visit_pointer(p0 as *mut MarkingVerifierBase, p1)
                },
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(MarkingVerifier, base.base_stack_visitor) as isize),
            type_info: std::ptr::null(),
            slots: StackVisitorVtable {
                destroy: |p0| unsafe {
                    MarkingVerifier::destroy((p0 as *mut u8).sub(offset_of!(MarkingVerifier, base.base_stack_visitor))
                        as *mut MarkingVerifier)
                },
                delete: |p0| unsafe {
                    MarkingVerifier::destroy((p0 as *mut u8).sub(offset_of!(MarkingVerifier, base.base_stack_visitor))
                        as *mut MarkingVerifier);
                    rt::operator_delete(
                        (p0 as *mut u8).sub(offset_of!(MarkingVerifier, base.base_stack_visitor)) as *mut rt::c_void
                    );
                },
                visit_pointer: |p0, p1| unsafe {
                    MarkingVerifierBase::visit_pointer(
                        (p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                            as *mut MarkingVerifierBase,
                        p1,
                    )
                },
            },
        },
    ));

impl VerificationState {
    pub unsafe fn verify_marked(this: *const Self, base_object_payload: *const rt::c_void) {
        let child_header = HeapObjectHeader::from_object(base_object_payload);
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(child_header) {
            v8_fatal(
                c"MarkingVerifier: Encountered unmarked object.\n#\n# Hint:\n#   %s (%p)\n#     \\-> %s (%p)".as_ptr(),
                rt::va!(
                    if !(*this).parent.is_null() {
                        HeapObjectHeader::get_name_with_heap_object_name(
                            (*this).parent,
                            HeapObjectNameForUnnamedObject::UseClassNameIfSupported,
                        )
                        .value
                    } else {
                        c"Stack".as_ptr()
                    },
                    if !(*this).parent.is_null() {
                        HeapObjectHeader::object_start((*this).parent)
                    } else {
                        std::ptr::null_mut::<u8>()
                    },
                    HeapObjectHeader::get_name_with_heap_object_name(
                        child_header,
                        HeapObjectNameForUnnamedObject::UseClassNameIfSupported
                    )
                    .value,
                    HeapObjectHeader::object_start(child_header)
                ),
            );
        }
    }
}

impl MarkingVerifierBase {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        collection_type: CollectionType,
        verification_state: *mut VerificationState,
        mut visitor: unique_ptr<Visitor, default_delete<Visitor>>,
    ) {
        let _visitor = rt::guard(&raw mut visitor);
        ConservativeTracingVisitor::construct(
            this as *mut ConservativeTracingVisitor,
            heap,
            HeapBase::page_backend_mut(heap),
            visitor.deref(),
        );
        *rt::base_after::<ConservativeTracingVisitor, _, StackVisitor>(this) = StackVisitor::new();
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE, 1);
        (*this).verification_state = verification_state;
        (*this).visitor = unique_ptr::<Visitor, default_delete<Visitor>>::new_move(&raw mut visitor);
        (*this).in_construction_objects_heap = FlatHashSetHeapObjectHeader::new();
        (*this).in_construction_objects_stack = FlatHashSetHeapObjectHeader::new();
        (*this).in_construction_objects = &raw mut (*this).in_construction_objects_heap;
        (*this).verifier_found_marked_bytes = 0;
        (*this).verifier_found_marked_bytes_are_exact = true;
        (*this).collection_type = collection_type;
        (*this).verifier_found_marked_bytes_in_pages = 0;
    }

    pub unsafe fn run(this: *mut Self, stack_state: EmbedderStackState, mut expected_marked_bytes: optional<usize>) {
        HeapVisitor::<Self>::traverse(
            this as *mut HeapVisitor<Self>,
            HeapBase::raw_heap_mut((*this).base_conservative_tracing_visitor.heap),
        );
        if expected_marked_bytes.to_bool() && (*this).verifier_found_marked_bytes_are_exact {
            // Report differences in marked objects, if possible.
            if *optional::<usize>::value_mut(&raw mut expected_marked_bytes) != (*this).verifier_found_marked_bytes
                && !matches!((*this).collection_type, CollectionType::Minor)
            {
                Self::report_differences(this, *optional::<usize>::value_mut(&raw mut expected_marked_bytes));
            }
            check_eq_3!(
                *optional::<usize>::value_mut(&raw mut expected_marked_bytes),
                (*this).verifier_found_marked_bytes,
                c"expected_marked_bytes.value() == verifier_found_marked_bytes_"
            );
            // Minor GCs use sticky markbits and as such cannot expect that the marked
            // bytes on pages match the marked bytes accumulated by the marker.
            if !matches!((*this).collection_type, CollectionType::Minor) {
                check_eq_3!(
                    *optional::<usize>::value_mut(&raw mut expected_marked_bytes),
                    (*this).verifier_found_marked_bytes_in_pages,
                    c"expected_marked_bytes.value() == verifier_found_marked_bytes_in_pages_"
                );
            }
        }
    }

    pub unsafe fn visit_in_construction_conservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        if ne::<FlatHashSetPolicy<*const HeapObjectHeader>, *const HeapObjectHeader>(
            &raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::find_mut::<
                *mut HeapObjectHeader,
                *const HeapObjectHeader,
                (),
                (),
                HashEqHash<*const HeapObjectHeader>,
            >(
                (*this).in_construction_objects as *mut raw_hash_set_2<FlatHashSetPolicy<*const HeapObjectHeader>>,
                &{ header },
            ),
            &raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::end_mut::<*const HeapObjectHeader>(
                (*this).in_construction_objects as *mut raw_hash_set_2<FlatHashSetPolicy<*const HeapObjectHeader>>,
            ),
        ) {
            return;
        }
        raw_hash_set_2::<FlatHashSetPolicy<*const HeapObjectHeader>>::insert_0::<*mut HeapObjectHeader>(
            (*this).in_construction_objects as *mut raw_hash_set_2<FlatHashSetPolicy<*const HeapObjectHeader>>,
            &{ header },
        );
        // Stack case: Parent is stack and this is merely ensuring that the object
        // itself is marked. If the object is marked, then it is being processed by
        // the on-heap phase.
        if (*(*this).verification_state).is_parent_on_stack() {
            VerificationState::verify_marked(
                (*this).verification_state,
                HeapObjectHeader::object_start(header) as *const rt::c_void,
            );
            return;
        }
        // Heap case: Dispatching parent object that must be marked (pre-condition).
        check!(HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header), c"header.IsMarked()");
        rt::known(callback)(this as *mut ConservativeTracingVisitor, header);
    }

    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        // Entry point for stack walk. The conservative visitor dispatches as follows:
        // - Fully constructed objects: Visit()
        // - Objects in construction: visit_in_construction_conservatively()
        ConservativeTracingVisitor::trace_conservatively_if_needed(this as *mut ConservativeTracingVisitor, address);
    }

    pub unsafe fn visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool {
        let v = BasePage::marked_bytes(page as *const BasePage);
        (*this).verifier_found_marked_bytes_in_pages = (*this).verifier_found_marked_bytes_in_pages.wrapping_add(v);
        // Continue visitation.
        false
    }
}

rt::forward!(MarkingVerifierBase as VisitNormalPage: visit_normal_page(this: *mut Self, page: *mut NormalPage) -> bool = Self::visit_normal_page);

impl MarkingVerifierBase {
    pub unsafe fn visit_large_page(this: *mut Self, page: *mut LargePage) -> bool {
        let v = BasePage::marked_bytes(page as *const BasePage);
        (*this).verifier_found_marked_bytes_in_pages = (*this).verifier_found_marked_bytes_in_pages.wrapping_add(v);
        // Continue visitation.
        false
    }
}

rt::forward!(MarkingVerifierBase as VisitLargePage: visit_large_page(this: *mut Self, page: *mut LargePage) -> bool = Self::visit_large_page);

#[cfg(not(feature = "libv8.so"))]
impl MarkingVerifierBase {
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        // Verify only non-free marked objects.
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        if matches!((*this).collection_type, CollectionType::Minor) {
            CagedHeap::instance();
            let age = AgeTable::get_age(
                &raw const (*CagedHeapLocalData::get()).age_table,
                CagedHeap::offset_from_address(HeapObjectHeader::object_start(header) as *const rt::c_void),
            );
            if matches!(age, AgeTableAge::Old) {
                // Do not verify old objects.
                return true;
            } else if matches!(age, AgeTableAge::Mixed) {
                // If the age is not known, the marked bytes may not be exact as possibly
                // old objects are verified as well.
                (*this).verifier_found_marked_bytes_are_exact = false;
            }
            // Verify young and unknown objects.
        }
        VerificationState::set_current_parent((*this).verification_state, header);
        if !HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            HeapObjectHeader::trace_impl::<{ AccessMode::NonAtomic as u8 }>(header, (*this).visitor.get());
        } else {
            // Dispatches to conservative tracing implementation.
            ConservativeTracingVisitor::trace_conservatively_if_needed_heap_object_header(
                this as *mut ConservativeTracingVisitor,
                header,
            );
        }
        {
            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
            let v = ObjectView::<{ AccessMode::NonAtomic as u8 }>::size(&raw mut t)
                .wrapping_add(size_of::<HeapObjectHeader>());
            (*this).verifier_found_marked_bytes = (*this).verifier_found_marked_bytes.wrapping_add(v);
        }
        VerificationState::set_current_parent((*this).verification_state, std::ptr::null::<HeapObjectHeader>());
        true
    }
}

rt::forward!(MarkingVerifierBase as VisitHeapObjectHeader: visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool = Self::visit_heap_object_header);

impl MarkingVerifierBase {
    pub unsafe fn report_differences(this: *const Self, expected_marked_bytes: usize) {
        OS::print_error(c"\n<--- Mismatch in marking verifier --->\n".as_ptr(), rt::va!());
        OS::print_error(
            c"Marked bytes: expected %zu vs. verifier found %zu, difference %zd\n".as_ptr(),
            rt::va!(
                expected_marked_bytes,
                (*this).verifier_found_marked_bytes,
                expected_marked_bytes.wrapping_sub((*this).verifier_found_marked_bytes)
            ),
        );
        OS::print_error(c"A list of pages with possibly mismatched marked objects follows.\n".as_ptr(), rt::va!());
        let range = HeapBase::raw_heap_mut((*this).base_conservative_tracing_visitor.heap);
        for space in rt::each(RawHeap::begin(range).__i, RawHeap::end(range).__i) {
            let range_2 = (*space).deref();
            for page in rt::values(BaseSpace::begin_mut(range_2).__i, BaseSpace::end_mut(range_2).__i) {
                let mut marked_bytes_on_page: usize = 0;
                if BasePage::is_large(page) {
                    let large_page = LargePage::from_mut(page) as *const LargePage;
                    let header = LargePage::object_header(large_page);
                    if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
                        {
                            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
                            marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                                ObjectView::<{ AccessMode::NonAtomic as u8 }>::size({
                                    ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
                                    &raw mut t
                                })
                                .wrapping_add(size_of::<HeapObjectHeader>()),
                            );
                        }
                    }
                    if marked_bytes_on_page == BasePage::marked_bytes(large_page as *const BasePage) {
                        continue;
                    }
                    Self::report_large_page(this, large_page, marked_bytes_on_page);
                    Self::report_heap_object_header(this, header);
                } else {
                    let normal_page = NormalPage::from_mut(page) as *const NormalPage;
                    let mut begin = NormalPage::begin(normal_page);
                    let end = NormalPage::end(normal_page);
                    while NormalPageIteratorImpl::<*const HeapObjectHeader>::ne(&raw const begin, end) {
                        let header = NormalPageIteratorImpl::<*const HeapObjectHeader>::deref(&raw mut begin);
                        if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
                            {
                                let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
                                marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                                    ObjectView::<{ AccessMode::NonAtomic as u8 }>::size({
                                        ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
                                        &raw mut t
                                    })
                                    .wrapping_add(size_of::<HeapObjectHeader>()),
                                );
                            }
                        }
                        NormalPageIteratorImpl::<*const HeapObjectHeader>::inc(&raw mut begin);
                    }
                    if marked_bytes_on_page == BasePage::marked_bytes(normal_page as *const BasePage) {
                        continue;
                    }
                    Self::report_normal_page(this, normal_page, marked_bytes_on_page);
                    let mut begin_2 = NormalPage::begin(normal_page);
                    let end_2 = NormalPage::end(normal_page);
                    while NormalPageIteratorImpl::<*const HeapObjectHeader>::ne(&raw const begin_2, end_2) {
                        let header = NormalPageIteratorImpl::<*const HeapObjectHeader>::deref(&raw mut begin_2);
                        Self::report_heap_object_header(this, header);
                        NormalPageIteratorImpl::<*const HeapObjectHeader>::inc(&raw mut begin_2);
                    }
                }
            }
        }
    }

    pub unsafe fn report_normal_page(this: *const Self, page: *const NormalPage, marked_bytes_on_page: usize) {
        OS::print_error(
            c"\nNormal page in space %zu:\nMarked bytes: expected %zu vs. verifier found %zu, difference %zd\n"
                .as_ptr(),
            rt::va!(
                BaseSpace::index(BasePage::space(page as *const BasePage)),
                BasePage::marked_bytes(page as *const BasePage),
                marked_bytes_on_page,
                BasePage::marked_bytes(page as *const BasePage).wrapping_sub(marked_bytes_on_page)
            ),
        );
    }

    pub unsafe fn report_large_page(this: *const Self, page: *const LargePage, marked_bytes_on_page: usize) {
        OS::print_error(
            c"\nLarge page in space %zu:\nMarked bytes: expected %zu vs. verifier found %zu, difference %zd\n".as_ptr(),
            rt::va!(
                BaseSpace::index(BasePage::space(page as *const BasePage)),
                BasePage::marked_bytes(page as *const BasePage),
                marked_bytes_on_page,
                BasePage::marked_bytes(page as *const BasePage).wrapping_sub(marked_bytes_on_page)
            ),
        );
    }

    pub unsafe fn report_heap_object_header(this: *const Self, header: *const HeapObjectHeader) {
        let name: *const i8 = if HeapObjectHeader::is_free::<{ AccessMode::NonAtomic as u8 }>(header) {
            c"free space".as_ptr()
        } else {
            HeapObjectHeader::get_name_with_heap_object_name(
                header,
                HeapObjectNameForUnnamedObject::UseClassNameIfSupported,
            )
            .value
        };
        OS::print_error(
            c"- %s at %p, size %zu, %s\n".as_ptr(),
            rt::va!(
                name,
                HeapObjectHeader::object_start(header),
                HeapObjectHeader::object_size::<{ AccessMode::NonAtomic as u8 }>(header),
                if HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
                    c"marked".as_ptr()
                } else {
                    c"unmarked".as_ptr()
                }
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationVisitor {
    pub base: Visitor,
    pub state: *mut VerificationState,
}

impl VerificationVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const VerificationVisitorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Visitor::destroy(this as *mut Visitor); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(VerificationVisitor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl VerificationVisitor {
    #[inline]
    pub unsafe fn new(state: *mut VerificationState) -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::create_key()), state };
        this.base.vptr = rt::table!(VERIFICATION_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor) {
        VerificationState::verify_marked((*this).state, desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        VerificationState::verify_marked((*this).state, desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        object: *const rt::c_void,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        // Contents of weak containers are found themselves through page iteration
        // and are treated strongly, similar to how they are treated strongly when
        // found through stack scanning. The verification here only makes sure that
        // the container itself is properly marked.
        VerificationState::verify_marked((*this).state, weak_desc.base_object_payload);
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
    pub handle_movable_reference: unsafe fn(*mut VerificationVisitor, *mut *const rt::c_void),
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
        type_info: std::ptr::null(),
        slots: VerificationVisitorVtable {
            destroy: VerificationVisitor::destroy,
            delete: |p0| unsafe {
                VerificationVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: VerificationVisitor::visit,
            visit_weak: VerificationVisitor::visit_weak,
            visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
            visit_weak_container: VerificationVisitor::visit_weak_container,
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
        },
    },));

impl MarkingVerifier {
    pub unsafe fn construct(this: *mut Self, heap_base: *mut HeapBase, collection_type: CollectionType) {
        (*this).base.base_conservative_tracing_visitor.vptr = rt::table!(MARKING_VERIFIER_VTABLE);
        (*this).base.base_stack_visitor.vptr = rt::table!(MARKING_VERIFIER_VTABLE, 1);
        MarkingVerifierBase::construct(
            this as *mut MarkingVerifierBase,
            heap_base,
            collection_type,
            &raw mut (*this).state,
            unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr::<
                unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>,
                VerificationVisitor,
            >(
                &mut rt::scoped(make_unique::<
                    VerificationVisitor,
                    unique_ptr<VerificationVisitor, default_delete<VerificationVisitor>>,
                >(VerificationVisitor::new(&raw mut (*this).state)))
                .0,
            ),
        );
        (*this).base.base_conservative_tracing_visitor.vptr = rt::table!(MARKING_VERIFIER_VTABLE);
        (*this).base.base_stack_visitor.vptr = rt::table!(MARKING_VERIFIER_VTABLE, 1);
        (*this).state = VerificationState::new();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/marking_verifier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
