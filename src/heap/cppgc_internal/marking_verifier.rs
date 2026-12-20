// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-verifier.cc, src/heap/cppgc-internal/marking-verifier.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::include::cppgc::internal::name_trait::heap_object_name_for_unnamed_object;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::lib::__optional::optional::optional_usize;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::platform::OS;
use crate::src::copies::lib::__memory::unique_ptr::{make_unique_827a, unique_ptr_Visitor};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_ne_iterator_ref_iterator_ref_1fcf4, raw_hash_set_8795,
};
use crate::src::heap::base::stack::{StackVisitor, StackVisitor_vtable};
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, collection_type};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{
    BasePage, LargePage, NormalPage, NormalPage_IteratorImpl_const_HeapObjectHeader,
};
use crate::src::heap::cppgc_internal::heap_space::BaseSpace;
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor_MarkingVerifierBase;
use crate::src::heap::cppgc_internal::object_view::ObjectView_0;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, VisitorFactory};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_d04b;

impl VerificationState {
    pub unsafe fn VerifyMarked(this: *const Self, base_object_payload: *const rt::c_void) {
        let child_header: *const HeapObjectHeader =
            HeapObjectHeader::internal_FromObject_void_ptr_b0838(base_object_payload);
        if !HeapObjectHeader::IsMarked_0(child_header) {
            V8_Fatal(
                c"MarkingVerifier: Encountered unmarked object.\n#\n# Hint:\n#   %s (%p)\n#     \\-> %s (%p)".as_ptr(),
                rt::va!(
                    if !(*this).parent_.is_null() {
                        HeapObjectHeader::GetName_HeapObjectNameForUnnamedObject(
                            (*this).parent_,
                            heap_object_name_for_unnamed_object::kUseClassNameIfSupported,
                        )
                        .value
                    } else {
                        c"Stack".as_ptr()
                    },
                    if !(*this).parent_.is_null() {
                        HeapObjectHeader::ObjectStart((*this).parent_)
                    } else {
                        std::ptr::null_mut::<u8>()
                    },
                    HeapObjectHeader::GetName_HeapObjectNameForUnnamedObject(
                        child_header,
                        heap_object_name_for_unnamed_object::kUseClassNameIfSupported
                    )
                    .value,
                    HeapObjectHeader::ObjectStart(child_header)
                ),
            );
        }
    }
}

impl MarkingVerifierBase {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        collection_type: CollectionType,
        verification_state: *mut VerificationState,
        mut visitor: unique_ptr_Visitor,
    ) {
        let _visitor = rt::guard(&raw mut visitor);
        ConservativeTracingVisitor::ctor(
            this as *mut ConservativeTracingVisitor,
            heap,
            HeapBase::page_backend(heap),
            visitor.op_deref_Visitor_ptr_0(),
        );
        (*this).base_StackVisitor = StackVisitor::new();
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const MarkingVerifierBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const MarkingVerifierBase_VTABLE.0.1.slots as *const rt::Table;
        (*this).verification_state_ = verification_state;
        (*this).visitor_ = unique_ptr_Visitor::new(&raw mut visitor);
        (*this).in_construction_objects_heap_ = flat_hash_set_d04b::new();
        (*this).in_construction_objects_stack_ = flat_hash_set_d04b::new();
        (*this).in_construction_objects_ = &raw mut (*this).in_construction_objects_heap_;
        (*this).verifier_found_marked_bytes_ = 0;
        (*this).verifier_found_marked_bytes_are_exact_ = true;
        (*this).collection_type_ = collection_type;
        (*this).verifier_found_marked_bytes_in_pages_ = 0;
    }

    pub unsafe fn Run(this: *mut Self, stack_state: EmbedderStackState, mut expected_marked_bytes: optional_usize) {
        HeapVisitor_MarkingVerifierBase::Traverse(
            this as *mut HeapVisitor_MarkingVerifierBase,
            HeapBase::raw_heap((*this).base_ConservativeTracingVisitor.heap_),
        );
        if expected_marked_bytes.__Cr_to_bool_const_8ddb6() && (*this).verifier_found_marked_bytes_are_exact_ {
            // Report differences in marked objects, if possible.
            if *optional_usize::value(&raw mut expected_marked_bytes) != (*this).verifier_found_marked_bytes_
                && (*this).collection_type_ != collection_type::kMinor
            {
                Self::ReportDifferences(this, *optional_usize::value(&raw mut expected_marked_bytes));
            }
            let _cmp = CmpEQImpl_usize_usize(
                *optional_usize::value(&raw mut expected_marked_bytes),
                (*this).verifier_found_marked_bytes_,
            );
            rt::check!(_cmp, V8_Fatal, c"expected_marked_bytes.value() == verifier_found_marked_bytes_");
            // Minor GCs use sticky markbits and as such cannot expect that the marked
            // bytes on pages match the marked bytes accumulated by the marker.
            if (*this).collection_type_ != collection_type::kMinor {
                let _cmp = CmpEQImpl_usize_usize(
                    *optional_usize::value(&raw mut expected_marked_bytes),
                    (*this).verifier_found_marked_bytes_in_pages_,
                );
                rt::check!(_cmp, V8_Fatal, c"expected_marked_bytes.value() == verifier_found_marked_bytes_in_pages_");
            }
        }
    }

    pub unsafe fn VisitInConstructionConservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        if container_internal_op_ne_iterator_ref_iterator_ref_1fcf4(
            &raw_hash_set_8795::find_HeapObjectHeader_ptr(
                (*this).in_construction_objects_ as *mut raw_hash_set_8795,
                &{ header },
            ),
            &raw_hash_set_8795::end((*this).in_construction_objects_ as *mut raw_hash_set_8795),
        ) {
            return;
        }
        raw_hash_set_8795::insert_HeapObjectHeader_ptr_0(
            (*this).in_construction_objects_ as *mut raw_hash_set_8795,
            &{ header },
        );
        // Stack case: Parent is stack and this is merely ensuring that the object
        // itself is marked. If the object is marked, then it is being processed by
        // the on-heap phase.
        if (*(*this).verification_state_).IsParentOnStack() {
            VerificationState::VerifyMarked(
                (*this).verification_state_,
                HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
            );
            return;
        }
        rt::check!(HeapObjectHeader::IsMarked_0(header), V8_Fatal, c"header.IsMarked()");
        rt::known(callback)(this as *mut ConservativeTracingVisitor, header);
    }

    pub unsafe fn VisitPointer(this: *mut Self, address: *const rt::c_void) {
        // Entry point for stack walk. The conservative visitor dispatches as follows:
        // - Fully constructed objects: Visit()
        // - Objects in construction: VisitInConstructionConservatively()
        ConservativeTracingVisitor::TraceConservativelyIfNeeded(this as *mut ConservativeTracingVisitor, address);
    }

    pub unsafe fn VisitNormalPage(this: *mut Self, page: *mut NormalPage) -> bool {
        let v_1 = BasePage::marked_bytes(page as *const BasePage);
        (*this).verifier_found_marked_bytes_in_pages_ = (*this).verifier_found_marked_bytes_in_pages_.wrapping_add(v_1);
        false
    }

    pub unsafe fn VisitLargePage(this: *mut Self, page: *mut LargePage) -> bool {
        let v_1 = BasePage::marked_bytes(page as *const BasePage);
        (*this).verifier_found_marked_bytes_in_pages_ = (*this).verifier_found_marked_bytes_in_pages_.wrapping_add(v_1);
        false
    }

    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        // Verify only non-free marked objects.
        if !HeapObjectHeader::IsMarked_0(header) {
            return true;
        }
        if (*this).collection_type_ == collection_type::kMinor {
            let caged_heap: *mut CagedHeap = CagedHeap::Instance();
            let age = AgeTable::GetAge(
                &raw const (*CagedHeapLocalData::Get()).age_table,
                CagedHeap::OffsetFromAddress_usize(HeapObjectHeader::ObjectStart(header) as *const rt::c_void),
            );
            if age == age_table_age::kOld {
                // Do not verify old objects.
                return true;
            } else if age == age_table_age::kMixed {
                // If the age is not known, the marked bytes may not be exact as possibly
                // old objects are verified as well.
                (*this).verifier_found_marked_bytes_are_exact_ = false;
            }
        }
        VerificationState::SetCurrentParent((*this).verification_state_, header);
        if !HeapObjectHeader::IsInConstruction_0(header) {
            HeapObjectHeader::TraceImpl_0(header, (*this).visitor_.get());
        } else {
            // Dispatches to conservative tracing implementation.
            ConservativeTracingVisitor::TraceConservativelyIfNeeded_HeapObjectHeader_ref(
                this as *mut ConservativeTracingVisitor,
                header,
            );
        }
        {
            let mut t_1 = rt::room!(ObjectView_0);
            ObjectView_0::ctor(&raw mut t_1, header);
            let v_2 = ObjectView_0::Size(&raw mut t_1).wrapping_add(size_of::<HeapObjectHeader>());
            (*this).verifier_found_marked_bytes_ = (*this).verifier_found_marked_bytes_.wrapping_add(v_2);
        }
        VerificationState::SetCurrentParent((*this).verification_state_, std::ptr::null::<HeapObjectHeader>());
        true
    }

    pub unsafe fn ReportDifferences(this: *const Self, expected_marked_bytes: usize) {
        OS::PrintError(c"\n<--- Mismatch in marking verifier --->\n".as_ptr(), rt::va!());
        OS::PrintError(
            c"Marked bytes: expected %zu vs. verifier found %zu, difference %zd\n".as_ptr(),
            rt::va!(
                expected_marked_bytes,
                (*this).verifier_found_marked_bytes_,
                expected_marked_bytes.wrapping_sub((*this).verifier_found_marked_bytes_)
            ),
        );
        OS::PrintError(c"A list of pages with possibly mismatched marked objects follows.\n".as_ptr(), rt::va!());
        let range_1: *mut RawHeap = HeapBase::raw_heap((*this).base_ConservativeTracingVisitor.heap_);
        for space in rt::each(RawHeap::begin(range_1).__i_, RawHeap::end(range_1).__i_) {
            let range_2: *mut BaseSpace = (*space).op_deref_BaseSpace_ptr_0();
            for page in rt::values(BaseSpace::begin(range_2).__i_, BaseSpace::end(range_2).__i_) {
                let mut marked_bytes_on_page: usize = 0;
                if BasePage::is_large(page) {
                    let large_page: *const LargePage = LargePage::internal_From_BasePage_ptr_458e0(page);
                    let header: *const HeapObjectHeader = LargePage::ObjectHeader_const(large_page);
                    if HeapObjectHeader::IsMarked_0(header) {
                        {
                            let mut t_1 = rt::room!(ObjectView_0);
                            marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                                ObjectView_0::Size({
                                    ObjectView_0::ctor(&raw mut t_1, header);
                                    &raw mut t_1
                                })
                                .wrapping_add(size_of::<HeapObjectHeader>()),
                            );
                        }
                    }
                    if marked_bytes_on_page == BasePage::marked_bytes(large_page as *const BasePage) {
                        continue;
                    }
                    Self::ReportLargePage(this, large_page, marked_bytes_on_page);
                    Self::ReportHeapObjectHeader(this, header);
                } else {
                    let normal_page: *const NormalPage = NormalPage::internal_From_BasePage_ptr_53d57(page);
                    let mut begin_3 = NormalPage::begin_const(normal_page);
                    let end_3 = NormalPage::end_const(normal_page);
                    while NormalPage_IteratorImpl_const_HeapObjectHeader::op_ne(&raw const begin_3, end_3) {
                        let header: *const HeapObjectHeader =
                            NormalPage_IteratorImpl_const_HeapObjectHeader::op_deref(&raw mut begin_3);
                        if HeapObjectHeader::IsMarked_0(header) {
                            {
                                let mut t_2 = rt::room!(ObjectView_0);
                                marked_bytes_on_page = marked_bytes_on_page.wrapping_add(
                                    ObjectView_0::Size({
                                        ObjectView_0::ctor(&raw mut t_2, header);
                                        &raw mut t_2
                                    })
                                    .wrapping_add(size_of::<HeapObjectHeader>()),
                                );
                            }
                        }
                        NormalPage_IteratorImpl_const_HeapObjectHeader::op_inc(&raw mut begin_3);
                    }
                    if marked_bytes_on_page == BasePage::marked_bytes(normal_page as *const BasePage) {
                        continue;
                    }
                    Self::ReportNormalPage(this, normal_page, marked_bytes_on_page);
                    let mut begin_4 = NormalPage::begin_const(normal_page);
                    let end_4 = NormalPage::end_const(normal_page);
                    while NormalPage_IteratorImpl_const_HeapObjectHeader::op_ne(&raw const begin_4, end_4) {
                        let header: *const HeapObjectHeader =
                            NormalPage_IteratorImpl_const_HeapObjectHeader::op_deref(&raw mut begin_4);
                        Self::ReportHeapObjectHeader(this, header);
                        NormalPage_IteratorImpl_const_HeapObjectHeader::op_inc(&raw mut begin_4);
                    }
                }
            }
        }
    }

    pub unsafe fn ReportNormalPage(this: *const Self, page: *const NormalPage, marked_bytes_on_page: usize) {
        OS::PrintError(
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

    pub unsafe fn ReportLargePage(this: *const Self, page: *const LargePage, marked_bytes_on_page: usize) {
        OS::PrintError(
            c"\nLarge page in space %zu:\nMarked bytes: expected %zu vs. verifier found %zu, difference %zd\n".as_ptr(),
            rt::va!(
                BaseSpace::index(BasePage::space(page as *const BasePage)),
                BasePage::marked_bytes(page as *const BasePage),
                marked_bytes_on_page,
                BasePage::marked_bytes(page as *const BasePage).wrapping_sub(marked_bytes_on_page)
            ),
        );
    }

    pub unsafe fn ReportHeapObjectHeader(this: *const Self, header: *const HeapObjectHeader) {
        let name: *const i8 = if HeapObjectHeader::IsFree_0(header) {
            c"free space".as_ptr()
        } else {
            HeapObjectHeader::GetName_HeapObjectNameForUnnamedObject(
                header,
                heap_object_name_for_unnamed_object::kUseClassNameIfSupported,
            )
            .value
        };
        OS::PrintError(
            c"- %s at %p, size %zu, %s\n".as_ptr(),
            rt::va!(
                name,
                HeapObjectHeader::ObjectStart(header),
                HeapObjectHeader::ObjectSize_0(header),
                if HeapObjectHeader::IsMarked_0(header) { c"marked".as_ptr() } else { c"unmarked".as_ptr() }
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationVisitor {
    pub base: Visitor,
    pub state_: *mut VerificationState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationVisitor_vtable {
    pub destroy: unsafe fn(*mut VerificationVisitor),
    pub delete: unsafe fn(*mut VerificationVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut VerificationVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const VerificationVisitor) -> bool,
    pub Visit: unsafe fn(*mut VerificationVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut VerificationVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut VerificationVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static VerificationVisitor_VTABLE: rt::Const<(rt::VTable<VerificationVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VerificationVisitor_vtable {
            destroy: VerificationVisitor::dtor,
            delete: |p0| unsafe {
                VerificationVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: VerificationVisitor::Visit,
            VisitWeak: VerificationVisitor::VisitWeak,
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
            VisitWeakContainer: VerificationVisitor::VisitWeakContainer,
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
        },
    },));

impl VerificationVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Visitor::dtor(this as *mut Visitor); }

    #[inline]
    pub unsafe fn new(state: *mut VerificationState) -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::CreateKey()), state_: state };
        this.base.vptr = &raw const VerificationVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor) {
        VerificationState::VerifyMarked((*this).state_, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        VerificationState::VerifyMarked((*this).state_, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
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
        VerificationState::VerifyMarked((*this).state_, weak_desc.base_object_payload);
    }
}

impl MarkingVerifier {
    pub unsafe fn ctor(this: *mut Self, heap_base: *mut HeapBase, collection_type: CollectionType) {
        (*this).base.base_ConservativeTracingVisitor.vptr =
            &raw const MarkingVerifier_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_StackVisitor.vptr = &raw const MarkingVerifier_VTABLE.0.1.slots as *const rt::Table;
        MarkingVerifierBase::ctor(
            this as *mut MarkingVerifierBase,
            heap_base,
            collection_type,
            &raw mut (*this).state_,
            unique_ptr_Visitor::new_c916(&mut rt::scoped(make_unique_827a(&raw mut (*this).state_)).0),
        );
        (*this).base.base_ConservativeTracingVisitor.vptr =
            &raw const MarkingVerifier_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_StackVisitor.vptr = &raw const MarkingVerifier_VTABLE.0.1.slots as *const rt::Table;
        (*this).state_ = VerificationState::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerificationState {
    pub parent_: *const HeapObjectHeader,
}

impl VerificationState {
    #[inline]
    pub unsafe fn new() -> Self { Self { parent_: std::ptr::null::<HeapObjectHeader>() } }

    #[inline]
    pub unsafe fn SetCurrentParent(this: *mut Self, header: *const HeapObjectHeader) { (*this).parent_ = header; }

    // No parent means parent was on stack.
    #[inline]
    pub unsafe fn IsParentOnStack(self) -> bool { self.parent_.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierBase {
    pub base_ConservativeTracingVisitor: ConservativeTracingVisitor,
    pub base_StackVisitor: StackVisitor,
    pub verification_state_: *mut VerificationState,
    pub visitor_: unique_ptr_Visitor,
    pub in_construction_objects_heap_: flat_hash_set_d04b,
    pub in_construction_objects_stack_: flat_hash_set_d04b,
    pub in_construction_objects_: *mut flat_hash_set_d04b,
    pub verifier_found_marked_bytes_: usize,
    pub verifier_found_marked_bytes_are_exact_: bool,
    pub collection_type_: CollectionType,
    pub verifier_found_marked_bytes_in_pages_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifierBase_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifierBase),
    pub delete: unsafe fn(*mut MarkingVerifierBase),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut MarkingVerifierBase, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut MarkingVerifierBase, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut MarkingVerifierBase,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut MarkingVerifierBase, *const rt::c_void),
}

pub static MarkingVerifierBase_VTABLE: rt::Const<(
    rt::VTable<MarkingVerifierBase_vtable>,
    rt::VTable<StackVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVerifierBase_vtable {
            destroy: MarkingVerifierBase::dtor,
            delete: |p0| unsafe {
                MarkingVerifierBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: |p0, p1| unsafe {
                ConservativeTracingVisitor::TraceConservativelyIfNeeded(p0 as *mut ConservativeTracingVisitor, p1)
            },
            VisitFullyConstructedConservatively: |p0, p1| unsafe {
                ConservativeTracingVisitor::VisitFullyConstructedConservatively(
                    p0 as *mut ConservativeTracingVisitor,
                    p1,
                )
            },
            VisitInConstructionConservatively: MarkingVerifierBase::VisitInConstructionConservatively,
            VisitPointer: MarkingVerifierBase::VisitPointer,
        },
    },
    rt::VTable {
        offset_to_top: -32,
        type_info: std::ptr::null(),
        slots: StackVisitor_vtable {
            destroy: |p0| unsafe { MarkingVerifierBase::dtor((p0 as *mut u8).sub(32) as *mut MarkingVerifierBase) },
            delete: |p0| unsafe {
                MarkingVerifierBase::dtor((p0 as *mut u8).sub(32) as *mut MarkingVerifierBase);
                rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
            },
            VisitPointer: |p0, p1| unsafe {
                MarkingVerifierBase::VisitPointer((p0 as *mut u8).sub(32) as *mut MarkingVerifierBase, p1)
            },
        },
    },
));

impl MarkingVerifierBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const MarkingVerifierBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const MarkingVerifierBase_VTABLE.0.1.slots as *const rt::Table;
        flat_hash_set_d04b::dtor(&raw mut (*this).in_construction_objects_stack_);
        flat_hash_set_d04b::dtor(&raw mut (*this).in_construction_objects_heap_);
        unique_ptr_Visitor::dtor(&raw mut (*this).visitor_);
        StackVisitor::dtor(&raw mut (*this).base_StackVisitor);
        ConservativeTracingVisitor::dtor(this as *mut ConservativeTracingVisitor);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifier {
    pub base: MarkingVerifierBase,
    pub state_: VerificationState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVerifier_vtable {
    pub destroy: unsafe fn(*mut MarkingVerifier),
    pub delete: unsafe fn(*mut MarkingVerifier),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut MarkingVerifier, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut MarkingVerifier, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut MarkingVerifier,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut MarkingVerifier, *const rt::c_void),
}

impl rt::Destroy for MarkingVerifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut MarkingVerifier) { MarkingVerifier::dtor(this) }
}

pub static MarkingVerifier_VTABLE: rt::Const<(rt::VTable<MarkingVerifier_vtable>, rt::VTable<StackVisitor_vtable>)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: MarkingVerifier_vtable {
                destroy: MarkingVerifier::dtor,
                delete: |p0| unsafe {
                    MarkingVerifier::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                TraceConservativelyIfNeeded: |p0, p1| unsafe {
                    ConservativeTracingVisitor::TraceConservativelyIfNeeded(p0 as *mut ConservativeTracingVisitor, p1)
                },
                VisitFullyConstructedConservatively: |p0, p1| unsafe {
                    ConservativeTracingVisitor::VisitFullyConstructedConservatively(
                        p0 as *mut ConservativeTracingVisitor,
                        p1,
                    )
                },
                VisitInConstructionConservatively: |p0, p1, p2| unsafe {
                    MarkingVerifierBase::VisitInConstructionConservatively(p0 as *mut MarkingVerifierBase, p1, p2)
                },
                VisitPointer: |p0, p1| unsafe { MarkingVerifierBase::VisitPointer(p0 as *mut MarkingVerifierBase, p1) },
            },
        },
        rt::VTable {
            offset_to_top: -32,
            type_info: std::ptr::null(),
            slots: StackVisitor_vtable {
                destroy: |p0| unsafe { MarkingVerifier::dtor((p0 as *mut u8).sub(32) as *mut MarkingVerifier) },
                delete: |p0| unsafe {
                    MarkingVerifier::dtor((p0 as *mut u8).sub(32) as *mut MarkingVerifier);
                    rt::operator_delete((p0 as *mut u8).sub(32) as *mut rt::c_void);
                },
                VisitPointer: |p0, p1| unsafe {
                    MarkingVerifierBase::VisitPointer((p0 as *mut u8).sub(32) as *mut MarkingVerifierBase, p1)
                },
            },
        },
    ));

impl MarkingVerifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierBase::dtor(this as *mut MarkingVerifierBase); }
}
