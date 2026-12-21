// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-promotion.cc, src/heap/read-only-promotion.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, NULL_TRUSTED_POINTER_HANDLE};
use crate::lib::hash_table;
use crate::lib::hash_table::ne_hash_const_iterator;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::unordered_map::{UnorderedMapU32U32, UnorderedMapU32Usize, eq, eq_hash_const_iterator, unordered_map};
use crate::lib::unordered_set::UnorderedSetKeyEqualSafe;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq, check_ne, check_with_msg, v8_fatal};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, JSDispatchHandle, SharedFlag};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, HeapObjectReferenceType, PtrComprCageBase, TrustedPointerMode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{
    EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, HeapObjectIterator, HeapObjectsFiltering,
    IterateRootsMode, SkipRoot,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::safepoint::SafepointScope;
use crate::src::heap::visit_object::visit_object;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{CastTraitsImpl, cast, is_2, trusted_cast, try_cast};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapObjectSlot,
};
use crate::src::objects::fixed_array::ArrayList;
use crate::src::objects::heap_object::{HeapObject, is_code_heap_object, is_exposed_trusted_object};
use crate::src::objects::instance_type::{
    is_access_check_info, is_accessor_info, is_array_list, is_code, is_code_wrapper, is_function_template_info,
    is_function_template_rare_data, is_interceptor_info, is_js_external_object, is_object_template_info, is_scope_info,
    is_shared_function_info, is_symbol,
};
use crate::src::objects::js_objects::JSExternalObject;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{
    CastTraitsCode, CastTraitsTemplateInfo, KeyEqualSafe, Object, ObjectHasher, print_instance_type,
};
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullObjectSlot, SLOT_DATA_SIZE_U32, SLOT_DATA_SIZE_USIZE, SlotBase, TrustedPointerSlot,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion, make_weak_heap_object};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::MaybeObject;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, RootVisitorVtable, SyncTag};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::segmented_table::UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_tag::{CODE_TRUSTED_POINTER_TAG, trusted_pointer_tag_from_instance_type};
use crate::src::utils::ostreams::{AsHex, print_as_hex};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotion {
    pub _empty: u8,
}

pub unsafe fn contains(s: Ptr<UnorderedSetKeyEqualSafe>, o: TaggedHeapObject) -> bool { s.count(o.p()) != 0 }

pub unsafe fn contains_unordered_map(
    s: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    o: TaggedHeapObject,
) -> bool {
    s.count(o.p()) != 0
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromoRecommendation {
    /// Do not promote this object.
    Reject,
    /// Do promote this object.
    Promote,
    /// Promote if it's referenced by an object that must be promoted, otherwise
    /// do not promote.
    /// This is a rare case when by looking at an object itself it's not clear
    /// whether it should be promoted or not. The decision can be made later
    /// only taking into account where it's used.
    /// One of such examples is ArrayList which shouldn't be promoted unless
    /// it's a value of TemplateInfoWithProperties::property_list or
    /// TemplateInfoWithProperties::property_accessors of a template that
    /// should be promoted to RO space.
    MatchHost,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Committee {
    pub isolate: Ptr<Isolate>,
    pub ref_encoder: ExternalReferenceEncoder,
    pub promo_accepted: UnorderedSetKeyEqualSafe,
    pub promo_rejected: UnorderedSetKeyEqualSafe,
    pub promo_deferred: UnorderedSetKeyEqualSafe,
}

impl Committee {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.promo_deferred.destroy();
        self.promo_rejected.destroy();
        self.promo_accepted.destroy();
    }
}

/// Recurses into all tagged slots of an object and tracks whether predicates
/// failed on any part of the subgraph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateVisitor {
    pub base: ObjectVisitor,
    pub committee: Ptr<Committee>,
    pub accepted_subgraph: Ptr<UnorderedSetKeyEqualSafe>,
    pub visited: Ptr<UnorderedSetKeyEqualSafe>,
    pub promotees: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
    pub maybe_host: optional_3<TaggedHeapObject>,
    pub first_rejected_slot_offset: i32,
}

rt::derives!(CandidateVisitor, base: ObjectVisitor);

impl CandidateVisitor {
    #[inline]
    pub unsafe fn new(
        committee: Ptr<Committee>,
        accepted_subgraph: Ptr<UnorderedSetKeyEqualSafe>,
        visited: Ptr<UnorderedSetKeyEqualSafe>,
        promotees: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
        maybe_host: optional_3<TaggedHeapObject>,
    ) -> Self {
        let mut this = Self {
            base: ObjectVisitor::new(),
            committee,
            accepted_subgraph,
            visited,
            promotees,
            maybe_host,
            first_rejected_slot_offset: -1,
        };
        this.vptr = Ptr::new(rt::table!(CANDIDATE_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn first_rejected_slot_offset(&self) -> i32 { self.first_rejected_slot_offset }

    #[inline]
    pub unsafe fn all_slots_are_promo_candidates(&self) -> bool { self.first_rejected_slot_offset == -1 }

    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        if !self.all_slots_are_promo_candidates() {
            return;
        }
        let slot = start;
        while slot.lt(end.base) {
            'next: {
                let maybe_object = slot.load_with_cage_base(PtrComprCageBase::from_isolate(self.committee.isolate));
                let mut heap_object = TaggedHeapObject::new();
                if !maybe_object.get_heap_object_with_result_weak(heap_object.p()) {
                    break 'next;
                }
                if !self.committee.evaluate_subgraph(
                    optional_3::from_value_2(host),
                    heap_object,
                    self.accepted_subgraph,
                    self.visited,
                    self.promotees,
                ) {
                    self.m().first_rejected_slot_offset = slot.address().wrapping_sub(host.address()) as i32;
                    rt::dcheck!(self.first_rejected_slot_offset >= 0);
                    return;
                }
            }
            slot.post_inc::<{ SLOT_DATA_SIZE_U32 }>(0);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers(
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }

    #[inline]
    // DCHECK(host->is_builtin());
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        let slot = host.raw_maybe_weak_field(offset_of!(HeapObject, map) as i32);
        self.visit_pointers(host, slot, slot.add(1));
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if !self.all_slots_are_promo_candidates() {
            return;
        }
        let handle = slot.relaxed_load_handle();
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let isolate = self.committee.isolate;
        let tpt =
            Ptr::to(&mut IsolateForSandbox::from_isolate(isolate)).get_trusted_pointer_table_for(slot.tag_range());
        let obj_addr = tpt.get(handle, slot.tag_range());
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(obj_addr));
        if !self.committee.evaluate_subgraph(
            optional_3::from_value_2(host),
            heap_object,
            self.accepted_subgraph,
            self.visited,
            self.promotees,
        ) {
            self.m().first_rejected_slot_offset = slot.address().wrapping_sub(host.address()) as i32;
            rt::dcheck!(self.first_rejected_slot_offset >= 0);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateVisitorVtable {
    pub destroy: unsafe fn(*mut CandidateVisitor),
    pub delete: unsafe fn(*mut CandidateVisitor),
    pub visit_pointers: unsafe fn(*mut CandidateVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut CandidateVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut CandidateVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut CandidateVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut CandidateVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut CandidateVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut CandidateVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut CandidateVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut CandidateVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut CandidateVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut CandidateVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut CandidateVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut CandidateVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut CandidateVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut CandidateVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut CandidateVisitor, usize),
}

impl Committee {
    #[inline]
    pub unsafe fn determine_promotees_isolate(
        ret: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
        isolate: Ptr<Isolate>,
        no_gc: DisallowGarbageCollection,
        safepoint_scope: Ptr<SafepointScope>,
    ) {
        rt::object!(t = Self::construct(isolate));
        t.determine_promotees(ret, safepoint_scope);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.ref_encoder.construct(isolate);
        self.m().promo_accepted = UnorderedSetKeyEqualSafe::new();
        self.m().promo_rejected = UnorderedSetKeyEqualSafe::new();
        self.m().promo_deferred = UnorderedSetKeyEqualSafe::new();
    }

    #[inline]
    pub unsafe fn determine_promotees(
        &self,
        ret: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
        safepoint_scope: Ptr<SafepointScope>,
    ) {
        // DCHECK(promo_accepted.empty());
        // DCHECK(promo_rejected.empty());
        // List of promotees as discovered in insertion order. Using the
        // `HeapObjectIterator` will visit pages in insertion order from a GC
        // perspective which is deterministic independent of the absolute pages
        // provided by the OS allocators in case of 32-bit builds (that don't use
        // cages).
        //
        // We keep a separate HeapObjectList as there's no standard-equivalent for a
        // hash set that can maintain insertion order.
        rt::scoped!(vector<TaggedHeapObject, allocator<TaggedHeapObject>>, promo_accepted_list = vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::new());
        // We assume that a full and precise GC has reclaimed all dead objects
        // and therefore that no filtering of unreachable objects is required here.
        rt::object!(
            it = HeapObjectIterator::construct_with_safepoint_scope(
                self.isolate.heap_mut(),
                safepoint_scope,
                HeapObjectsFiltering::NoFiltering
            )
        );
        let mut o = it.next();
        while !o.is_null() {
            'next: {
                rt::dcheck!(!HeapLayout::in_read_only_space(o));
                // Note that cycles prevent us from promoting/rejecting each subgraph as
                // we visit it, since locally we cannot determine whether the deferred
                // decision on the 'cycle object' will be 'promote' or 'reject'. This
                // could be solved if necessary (with more complex code), but for now
                // there are no performance issues.
                rt::scoped!(UnorderedSetKeyEqualSafe, accepted_subgraph = UnorderedSetKeyEqualSafe::new()); // Either all are accepted or none.
                rt::scoped!(vector<TaggedHeapObject, allocator<TaggedHeapObject>>, accepted_subgraph_list = vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::new());
                rt::scoped!(UnorderedSetKeyEqualSafe, visited = UnorderedSetKeyEqualSafe::new()); // Cycle detection.
                if !self.evaluate_subgraph(
                    optional_3::from_nullopt_t(NULLOPT),
                    o,
                    accepted_subgraph.p(),
                    visited.p(),
                    accepted_subgraph_list.p(),
                ) {
                    break 'next;
                }
                if accepted_subgraph.empty() {
                    break 'next;
                }
                if V8_FLAGS.trace_read_only_promotion.to_value() {
                    Self::log_accepted_promotion_set(accepted_subgraph.p());
                }
                self.promo_accepted
                    .insert_copy_with_last_heap_object(accepted_subgraph.begin_mut(), accepted_subgraph.end_mut());
                promo_accepted_list.insert_copy_with_last(
                    __wrap_iter::from_ptr(promo_accepted_list.end_mut()),
                    accepted_subgraph_list.begin_mut(),
                    accepted_subgraph_list.end_mut(),
                );
            }
            o = it.next();
        }
        if V8_FLAGS.trace_read_only_promotion.to_value() {
            let begin = self.promo_deferred.begin_mut();
            let end = self.promo_deferred.end_mut();
            while ne_hash_const_iterator(begin, end) {
                let mut o = *begin.deref();
                self.log_rejected_promotion_for_no_matching_host(o);
                begin.inc();
            }
        }
        // Remove duplicates from the promo_accepted_list. Note we have to jump
        // through these hoops in order to preserve deterministic ordering
        // (otherwise simply using the promo_accepted set would be sufficient).
        rt::scoped!(UnorderedSetKeyEqualSafe, seen_promotees = UnorderedSetKeyEqualSafe::new());
        *ret.m() = vector::new();
        let _promotees = rt::guard(ret);
        ret.reserve(promo_accepted_list.size());
        for o in rt::values(promo_accepted_list.begin_mut().__i, promo_accepted_list.end_mut().__i) {
            if contains(seen_promotees.p(), o) {
                continue;
            }
            seen_promotees.insert_copy(o.p());
            ret.push_back_copy(o);
        }
        check_eq!(ret.size(), self.promo_accepted.size(), c"promotees.size() == promo_accepted_.size()");
        core::mem::forget(_promotees);
    }

    /// Returns `false` if the subgraph rooted at `o` is rejected.
    /// Returns `true` if it is accepted, or if we've reached a cycle and `o`
    /// will be processed further up the callchain.
    #[inline]
    pub unsafe fn evaluate_subgraph(
        &self,
        maybe_host: optional_3<TaggedHeapObject>,
        o: TaggedHeapObject,
        accepted_subgraph: Ptr<UnorderedSetKeyEqualSafe>,
        visited: Ptr<UnorderedSetKeyEqualSafe>,
        promotees: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
    ) -> bool {
        if HeapLayout::in_read_only_space(o) {
            return true;
        }
        if contains(self.promo_rejected.p(), o) {
            return false;
        }
        if contains(self.promo_accepted.p(), o) {
            return true;
        }
        if contains(visited, o) {
            return true;
        }
        visited.insert_copy(o.p());
        let recommendation = Self::get_promo_recommendation(self.p(), self.isolate, o);
        match recommendation {
            PromoRecommendation::Promote => {}
            PromoRecommendation::Reject => {
                let mut parts = self.promo_rejected.insert_copy(o.p());
                let inserted = parts.second.p();
                if V8_FLAGS.trace_read_only_promotion.to_value() && *inserted {
                    Self::log_rejected_promotion_for_failed_predicate(o);
                }
                return false;
            }
            PromoRecommendation::MatchHost => {
                if !maybe_host.base.has_value() {
                    // We've met this object during regular heap iteration and don't know
                    // yet how it's used. Postpone the decision for later.
                    rt::dcheck!(!contains(self.promo_deferred.p(), o));
                    self.promo_deferred.insert_copy(o.p());
                    visited.erase_value(o.p());
                    return false;
                }
                // This object is referenced by another promotion candidate, so
                // let this one be promoted too.
                self.promo_deferred.erase_value(o.p());
            }
        }
        // Recurse into outgoing pointers.
        let mut v = CandidateVisitor::new(self.p(), accepted_subgraph, visited, promotees, maybe_host);
        visit_object(self.isolate, o, v.p().cast());
        if !v.all_slots_are_promo_candidates() {
            let mut parts = self.promo_rejected.insert_copy(o.p());
            let inserted = parts.second.p();
            if V8_FLAGS.trace_read_only_promotion.to_value() && *inserted {
                self.log_rejected_promotion_for_invalid_subgraph(o, v.first_rejected_slot_offset());
            }
            let mut info = <Tagged<TemplateInfo>>::new();
            if try_cast::<
                TemplateInfo,
                HeapObject,
                _,
                _,
                CastTraitsImpl<TemplateInfo>,
                CastTraitsTemplateInfo,
                (),
                _,
                CastTraitsTemplateInfo,
                (),
                _,
                _,
                _,
                _,
            >(o, info.p())
            {
                check_with_msg!(!info.should_promote_to_read_only(), c"v8::Template was asked to be promoted to read only space but it wasn't possible. Use --trace-read-only-promotion for debugging.");
            }
            return false;
        }
        accepted_subgraph.insert_copy(o.p());
        promotees.push_back_copy(o);
        // Some sanity checks for general-purpose objects (they should be included
        // only as a part of expected hosts).
        // DCHECK_IMPLIES(is_array_list(o), maybe_host.has_value() && is_template_info_with_properties(maybe_host.value()));
        true
    }

    // TODO(jgruber): Don't forget to extend ReadOnlyPromotionImpl::verify when
    // adding new object types here.

    #[inline]
    pub unsafe fn get_promo_recommendation(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: TaggedHeapObject,
    ) -> PromoRecommendation {
        let itype = o.map().instance_type();
        // if { ... } else
        if is_access_check_info(itype) {
            Self::get_promo_recommendation_access_check_info(
                committee,
                isolate,
                cast::<AccessCheckInfo, HeapObject, _, _>(o),
            )
        } else if is_accessor_info(itype) {
            Self::get_promo_recommendation_accessor_info(committee, isolate, cast::<AccessorInfo, HeapObject, _, _>(o))
        } else if is_array_list(itype) {
            Self::get_promo_recommendation_array_list(committee, isolate, cast::<ArrayList, HeapObject, _, _>(o))
        } else if is_code(itype) {
            Self::get_promo_recommendation_code(committee, isolate, trusted_cast::<Code, HeapObject, _, _>(o))
        } else if is_code_wrapper(itype) {
            Self::get_promo_recommendation_code_wrapper(committee, isolate, cast::<CodeWrapper, HeapObject, _, _>(o))
        } else if is_js_external_object(itype) {
            Self::get_promo_recommendation_js_external_object(
                committee,
                isolate,
                cast::<JSExternalObject, HeapObject, _, _>(o),
            )
        } else if is_object_template_info(itype) {
            Self::get_promo_recommendation_object_template_info(
                committee,
                isolate,
                cast::<ObjectTemplateInfo, HeapObject, _, _>(o),
            )
        } else if is_function_template_info(itype) {
            Self::get_promo_recommendation_function_template_info(
                committee,
                isolate,
                cast::<FunctionTemplateInfo, HeapObject, _, _>(o),
            )
        } else if is_function_template_rare_data(itype) {
            Self::get_promo_recommendation_function_template_rare_data(
                committee,
                isolate,
                cast::<FunctionTemplateRareData, HeapObject, _, _>(o),
            )
        } else if is_interceptor_info(itype) {
            Self::get_promo_recommendation_interceptor_info(
                committee,
                isolate,
                cast::<InterceptorInfo, HeapObject, _, _>(o),
            )
        } else if is_scope_info(itype) {
            Self::get_promo_recommendation_scope_info(committee, isolate, cast::<ScopeInfo, HeapObject, _, _>(o))
        } else if is_shared_function_info(itype) {
            Self::get_promo_recommendation_shared_function_info(
                committee,
                isolate,
                cast::<SharedFunctionInfo, HeapObject, _, _>(o),
            )
        } else if is_symbol(itype) {
            Self::get_promo_recommendation_symbol(committee, isolate, cast::<Symbol, HeapObject, _, _>(o))
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_access_check_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<AccessCheckInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_accessor_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<AccessorInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_array_list(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<ArrayList>,
    ) -> PromoRecommendation {
        PromoRecommendation::MatchHost
    }

    /// Promote v8::External only if it's used by a v8::Template that was
    /// explicitly requested to be promoted to RO space.
    #[inline]
    pub unsafe fn get_promo_recommendation_js_external_object(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<JSExternalObject>,
    ) -> PromoRecommendation {
        // Promote v8::External only if it's used by a v8::Template that was
        // explicitly requested to be promoted to RO space.
        PromoRecommendation::MatchHost
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_function_template_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<FunctionTemplateInfo>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::FunctionTemplate::seal_and_prepare_for_promotion_to_read_only(..).
        if o.should_promote_to_read_only() { PromoRecommendation::Promote } else { PromoRecommendation::Reject }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_function_template_rare_data(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<FunctionTemplateRareData>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_code(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<Code>,
    ) -> PromoRecommendation {
        if Builtins::kCodeObjectsAreInROSpace && o.is_builtin() {
            PromoRecommendation::Promote
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_code_wrapper(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<CodeWrapper>,
    ) -> PromoRecommendation {
        Self::get_promo_recommendation_code(committee, isolate, o.code(IsolateForSandbox::from_isolate(isolate)))
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_interceptor_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<InterceptorInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_object_template_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<ObjectTemplateInfo>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::ObjectTemplate::seal_and_prepare_for_promotion_to_read_only(..).
        if o.should_promote_to_read_only() { PromoRecommendation::Promote } else { PromoRecommendation::Reject }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_scope_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<ScopeInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_shared_function_info(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<SharedFunctionInfo>,
    ) -> PromoRecommendation {
        // Only internal SFIs are guaranteed to remain immutable.
        if o.has_script(ACQUIRE_LOAD) {
            return PromoRecommendation::Reject;
        }
        // Illegal is used for js_global_object_function, which is created during
        // bootstrapping but never rooted. We currently assumed that all objects in
        // the snapshot are live. But RO space is 1) not GC'd and 2) serialized
        // verbatim, preserving dead objects. As a workaround, exclude this builtin
        // id from RO allocation.
        // TODO(jgruber): A better solution. Remove the liveness assumption (see
        // test-heap-profiler.cc)? Overwrite dead RO objects with fillers
        // pre-serialization? Implement a RO GC pass pre-serialization?
        if o.has_builtin_id() && o.builtin_id() != builtin::Illegal {
            // Any uncompiled builtin SFI must have a script and have been rejected
            // above.
            check_ne!(o.builtin_id(), builtin::CompileLazy, c"o->builtin_id() != Builtin::kCompileLazy");
            return PromoRecommendation::Promote;
        }
        // Api functions are good candidates for promotion.
        if o.is_api_function() {
            return PromoRecommendation::Promote;
        }
        PromoRecommendation::Reject
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_symbol(
        committee: Ptr<Self>,
        isolate: Ptr<Isolate>,
        o: Tagged<Symbol>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }
}

impl CandidateVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { ObjectVisitor::destroy(self); }
}

pub static CANDIDATE_VISITOR_VTABLE: rt::Const<(rt::VTable<CandidateVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CandidateVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers_compressed_object_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_external_pointer(rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ObjectVisitor)
                .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
    },
},));

impl Committee {
    #[inline]
    pub unsafe fn log_accepted_promotion_set(os: Ptr<UnorderedSetKeyEqualSafe>) {
        print_str(cout.p(), c"ro-promotion: accepted set {".p());
        let begin = os.begin();
        let end = os.end();
        while ne_hash_const_iterator(begin, end) {
            let o = *begin.deref();
            print_str(cout.p().shl_void(Ptr::new(o.base.ptr() as *mut rt::c_void)), c", ".p());
            begin.inc();
        }
        print_str(cout.p(), c"}\n".p());
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_failed_predicate(o: TaggedHeapObject) {
        print_str(
            print_str(
                print_instance_type(
                    print_str(
                        print_str(cout.p(), c"ro-promotion: rejected due to failed predicate ".p())
                            .shl_void(Ptr::new(o.base.ptr() as *mut rt::c_void)),
                        c" (".p(),
                    ),
                    o.map().instance_type(),
                ),
                c")".p(),
            ),
            c"\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_no_matching_host(&self, o: TaggedHeapObject) {
        print_str(
            print_str(
                print_instance_type(
                    print_str(
                        print_str(
                            cout.p(),
                            c"ro-promotion: rejected because it wasn't included into any accepted set ".p(),
                        )
                        .shl_void(Ptr::new(o.base.ptr() as *mut rt::c_void)),
                        c" (".p(),
                    ),
                    o.map().instance_type(),
                ),
                c")".p(),
            ),
            c"\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_invalid_subgraph(
        &self,
        o: TaggedHeapObject,
        first_rejected_slot_offset: i32,
    ) {
        print_str(
            print_str(
                print_str(
                    print_instance_type(
                        print_str(
                            print_str(cout.p(), c"ro-promotion: rejected due to rejected subgraph ".p())
                                .shl_void(Ptr::new(o.base.ptr() as *mut rt::c_void)),
                            c" (".p(),
                        ),
                        o.map().instance_type(),
                    ),
                    c")".p(),
                ),
                c" at slot offset ".p(),
            )
            .shl_i32(first_rejected_slot_offset),
            c" ".p(),
        );
        let slot = o.raw_maybe_weak_field(first_rejected_slot_offset);
        let maybe_object = slot.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
        let mut heap_object = TaggedHeapObject::new();
        if maybe_object.get_heap_object_with_result_weak(heap_object.p()) {
            print_str(
                print_str(
                    print_instance_type(
                        print_str(cout.p().shl_void(Ptr::new(heap_object.base.ptr() as *mut rt::c_void)), c" (".p()),
                        heap_object.map().instance_type(),
                    ),
                    c")".p(),
                ),
                c"\n".p(),
            );
        } else {
            print_str(cout.p(), c"<cleared weak object>\n".p());
        }
    }
}

impl rt::Destroy for Committee {
    #[inline(always)]
    unsafe fn destroy(this: *mut Committee) { Committee::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotionImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatePointersVisitor {
    pub base_object_visitor: ObjectVisitor,
    pub base_root_visitor: RootVisitor,
    pub isolate: Ptr<Isolate>,
    pub moves: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    pub promoted_objects: UnorderedSetKeyEqualSafe,
    pub code_pointer_moves: UnorderedMapU32U32,
    pub promoted_code_to_handle: UnorderedMapU32Usize,
}

rt::derives!(UpdatePointersVisitor, base_object_visitor: ObjectVisitor);

impl UpdatePointersVisitor {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        moves: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    ) {
        *self.p().cast::<ObjectVisitor>().m() = ObjectVisitor::new();
        *rt::base_after!(self.p(), ObjectVisitor, RootVisitor).m() = RootVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(UPDATE_POINTERS_VISITOR_VTABLE));
        self.m().base_root_visitor.vptr = Ptr::new(rt::table!(UPDATE_POINTERS_VISITOR_VTABLE, 1));
        self.m().isolate = isolate;
        self.m().moves = moves;
        self.m().promoted_objects = UnorderedSetKeyEqualSafe::new();
        self.m().code_pointer_moves = UnorderedMapU32U32::new();
        self.m().promoted_code_to_handle = UnorderedMapU32Usize::new();
        let begin = self.moves.begin();
        let end = self.moves.end();
        while !eq_hash_const_iterator(begin, end) {
            let mut dst = begin.deref().second;
            self.promoted_objects.emplace::<Ptr<TaggedHeapObject>>(dst.p());
            if is_exposed_trusted_object(dst) {
                self.promote_trusted_pointer_entry_for(trusted_cast::<ExposedTrustedObject, HeapObject, _, _>(dst));
            }
            begin.inc();
        }
    }

    /// The RootVisitor interface.
    #[inline]
    pub unsafe fn visit_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let slot = start;
        while slot.lt(end.base) {
            self.process_slot(root, slot);
            slot.post_inc::<{ SLOT_DATA_SIZE_USIZE }>(0);
        }
    }

    /// The ObjectVisitor interface.
    #[inline]
    pub unsafe fn visit_pointers(
        &self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let slot = start;
        while slot.lt(end.base) {
            self.process_slot_heap_object(host, slot);
            slot.post_inc::<{ SLOT_DATA_SIZE_U32 }>(0);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_object_slot(
        &self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        self.visit_pointers(
            host,
            CompressedMaybeObjectSlot::from_slot_base(start.base),
            CompressedMaybeObjectSlot::from_slot_base(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(&self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // InstructionStream objects never move to RO space.
    }

    #[inline]
    pub unsafe fn visit_map_pointer(&self, host: TaggedHeapObject) {
        self.process_slot_heap_object(host, host.raw_maybe_weak_field(offset_of!(HeapObject, map) as i32));
    }

    #[inline]
    pub unsafe fn visit_external_pointer(&self, host: TaggedHeapObject, slot: ExternalPointerSlot) {
        if hash_table::eq_hash_const_iterator(self.promoted_objects.find_mut(host.p()), self.promoted_objects.end_mut())
        {
            return;
        }
        // If we reach here, `host` is a moved object with external pointer slots
        // located in RO space. To preserve the 1:1 relation between slots and
        // table entries, allocate a new entry (in
        // read_only_external_pointer_space) now.
        let slot_value = slot.load(IsolateForSandbox::from_isolate(self.isolate));
        // `slot` can have a tag range, but for slot.init below we need an exact
        // tag. Therefore we load the actual tag of the slot. However, we do that
        // only if there is actually a value stored in the slot. If not, then the
        // slot is uninitialized, and so far code with tag ranges only handles
        // initialized slots. Therefore we can use the exact tag of the slot.
        let tag: ExternalPointerTag = if slot_value != 0 {
            slot.load_tag(IsolateForSandbox::from_isolate(self.isolate))
        } else {
            slot.exact_tag()
        };
        slot.init(IsolateForSandbox::from_isolate(self.isolate), host, slot_value, tag);
        if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
            self.log_updated_external_pointer_table_entry(host, slot, slot_value);
        }
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        self.visit_code_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        self.visit_code_pointer(host, slot);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        &self,
        root: Root,
        description: Ptr<i8>,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        // We shouldn't have moved any string table contents (which is what
        // OffHeapObjectSlot currently refers to).
        let slot = start;
        while slot.base.base.lt(end.base.base) {
            'next: {
                let o = slot.base.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
                if !is_heap_object(o) {
                    break 'next;
                }
                check!(
                    !contains_unordered_map(self.moves, cast::<HeapObject, Object, _, _>(o)),
                    c"!Contains(*moves_, Cast<HeapObject>(o))"
                );
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&slot, 0);
        }
    }

    #[inline]
    pub unsafe fn zap_old_code_pointer_table_entries(&self) {
        let tpt = Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate))
            .get_trusted_pointer_table_for(CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG));
        let begin = self.code_pointer_moves.begin_mut();
        let end = self.code_pointer_moves.end_mut();
        while !eq(begin, end) {
            let old_handle = begin.deref().first;
            tpt.zap(old_handle);
            begin.inc();
        }
    }

    #[inline]
    pub unsafe fn process_slot(&self, root: Root, slot: FullObjectSlot) {
        let old_slot_value_obj = slot.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
        if !is_heap_object(old_slot_value_obj) {
            return;
        }
        let old_slot_value = cast::<HeapObject, Object, _, TaggedHeapObject>(old_slot_value_obj);
        let it = self.moves.find(old_slot_value.p());
        if eq_hash_const_iterator(it, self.moves.end()) {
            return;
        }
        let new_slot_value = it.second;
        slot.store(TaggedObject::from_tagged_impl(new_slot_value.base));
        if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
            self.log_updated_pointer(root, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn process_slot_heap_object(&self, host: TaggedHeapObject, slot: CompressedMaybeObjectSlot) {
        let old_value = slot.load_with_cage_base(PtrComprCageBase::from_isolate(self.isolate));
        let mut old_slot_value = TaggedHeapObject::new();
        if !old_value.get_heap_object_with_result_weak(old_slot_value.p()) {
            return;
        }
        let it = self.moves.find(old_slot_value.p());
        if eq_hash_const_iterator(it, self.moves.end()) {
            return;
        }
        let new_slot_value = it.second;
        slot.store(if old_value.is_weak_weak() { TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(new_slot_value)) } else { TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(new_slot_value) });
        if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
            self.log_updated_pointer_heap_object(host, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn visit_code_pointer(&self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let old_handle = slot.relaxed_load_handle();
        if old_handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let tpt =
            Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate)).get_trusted_pointer_table_for(slot.tag_range());
        let old_obj_addr = tpt.get(old_handle, slot.tag_range());
        let old_obj = cast::<HeapObject, Object, _, TaggedHeapObject>(TaggedObject::with_usize(old_obj_addr));
        let it = self.moves.find(old_obj.p());
        if !eq_hash_const_iterator(it, self.moves.end()) {
            let promoted_obj =
                trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(it.second);
            let it2 = self.promoted_code_to_handle.find_mut_2(Ptr::to(&mut promoted_obj.base.address()));
            if !eq(it2, self.promoted_code_to_handle.end_mut()) {
                let new_handle = it2.second;
                slot.relaxed_store_handle(new_handle);
                if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
                    self.log_updated_code_pointer_table_entry(host, slot, old_handle, new_handle);
                }
            }
        } else if HeapLayout::in_read_only_space(old_obj) {
            let new_handle = trusted_cast::<ExposedTrustedObject, HeapObject, _, Tagged<ExposedTrustedObject>>(old_obj)
                .self_trusted_pointer_handle();
            slot.relaxed_store_handle(new_handle);
            if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
                self.log_updated_code_pointer_table_entry(host, slot, old_handle, new_handle);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn promote_trusted_pointer_entry_for(&self, obj: Tagged<ExposedTrustedObject>) {
        // If we reach here, `obj` is a moved ExposedTrustedObject located in RO
        // space.
        {
            rt::check!(HeapLayout::in_read_only_space(obj.base), v8_fatal, c"HeapLayout::InReadOnlySpace(obj)");
        }
        let instance_type = obj.map().instance_type();
        let shared = SharedFlag::new(HeapLayout::in_any_shared_space(obj.base));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        let slot = obj.raw_trusted_pointer_field(
            offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
            CppHeapPointerTagRange::new(tag),
        );
        let mut old_handle = slot.relaxed_load_handle();
        if old_handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let tpt = Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate))
            .get_trusted_pointer_table_for(CppHeapPointerTagRange::new(tag));
        // To preserve the 1:1 relation between slots and table entries,
        // allocate a new entry (in the trusted_pointer_space of the RO heap) now.
        // The slot will be updated later, when the object is visited.
        let space = Ptr::to(&mut IsolateForSandbox::from_isolate(self.isolate))
            .get_trusted_pointer_table_space_for(CppHeapPointerTagRange::new(tag), slot.address());
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate));
        rt::object!(scope = TrustedPointerPublishingScope::construct(self.isolate, no_js));
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(tpt.base.base.base.p()));
        let mut new_handle = tpt.allocate_and_initialize_entry(space, obj.base.base.ptr(), tag, scope);
        scope.mark_success();
        self.code_pointer_moves.emplace::<Ptr<u32>, Ptr<u32>, u32>(old_handle.p(), new_handle.p());
        self.promoted_code_to_handle.emplace::<usize, Ptr<u32>, u32>(Ptr::to(&mut obj.base.address()), new_handle.p());
        if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
            if is_2::<Code, _, _, CastTraitsCode, _>(obj) {
                ReadOnlyPromotionImpl::log_promoted_code_pointer_table_entry(
                    trusted_cast::<Code, ExposedTrustedObject, _, _>(obj),
                    old_handle,
                    new_handle,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn log_updated_pointer(
        &self,
        root: Root,
        slot: FullObjectSlot,
        old_slot_value: TaggedHeapObject,
        new_slot_value: TaggedHeapObject,
    ) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(cout.p(), c"ro-promotion: updated pointer {root ".p()).shl_i32(root as i32),
                        c" slot ".p(),
                    )
                    .shl_void(Ptr::new(slot.address() as *mut rt::c_void)),
                    c" from ".p(),
                )
                .shl_void(Ptr::new(old_slot_value.base.ptr() as *mut rt::c_void)),
                c" to ".p(),
            )
            .shl_void(Ptr::new(new_slot_value.base.ptr() as *mut rt::c_void)),
            c"}\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_pointer_heap_object(
        &self,
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        old_slot_value: TaggedHeapObject,
        new_slot_value: TaggedHeapObject,
    ) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(cout.p(), c"ro-promotion: updated pointer {host ".p())
                            .shl_void(Ptr::new(host.address() as *mut rt::c_void)),
                        c" slot ".p(),
                    )
                    .shl_void(Ptr::new(slot.address() as *mut rt::c_void)),
                    c" from ".p(),
                )
                .shl_void(Ptr::new(old_slot_value.base.ptr() as *mut rt::c_void)),
                c" to ".p(),
            )
            .shl_void(Ptr::new(new_slot_value.base.ptr() as *mut rt::c_void)),
            c"}\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_external_pointer_table_entry(
        &self,
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        slot_value: usize,
    ) {
        print_str(
            print_str(
                print_str(
                    print_str(cout.p(), c"ro-promotion: updated external pointer slot {host ".p())
                        .shl_void(Ptr::new(host.address() as *mut rt::c_void)),
                    c" slot ".p(),
                )
                .shl_void(Ptr::new(slot.address() as *mut rt::c_void)),
                c" slot_value ".p(),
            )
            .shl_void(Ptr::new(slot_value as *mut rt::c_void)),
            c"}\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_code_pointer_table_entry(
        &self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        old_handle: u32,
        new_handle: u32,
    ) {
        print_str(
            print_as_hex(
                print_str(
                    print_as_hex(
                        print_str(
                            print_str(
                                print_str(cout.p(), c"ro-promotion: updated code pointer table entry {host ".p())
                                    .shl_void(Ptr::new(host.address() as *mut rt::c_void)),
                                c" slot ".p(),
                            )
                            .shl_void(Ptr::new(slot.address() as *mut rt::c_void)),
                            c" from ".p(),
                        ),
                        Ptr::to(&mut AsHex::new(old_handle as usize, 8, true)),
                    ),
                    c" to ".p(),
                ),
                Ptr::to(&mut AsHex::new(new_handle as usize, 8, true)),
            ),
            c"}\n".p(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdatePointersVisitorVtable {
    pub destroy: unsafe fn(*mut UpdatePointersVisitor),
    pub delete: unsafe fn(*mut UpdatePointersVisitor),
    pub visit_pointers: unsafe fn(*mut UpdatePointersVisitor, usize, usize, usize),
    pub visit_pointers_2: unsafe fn(*mut UpdatePointersVisitor, usize, usize, usize),
    pub visit_instruction_stream_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_custom_weak_pointers: unsafe fn(*mut UpdatePointersVisitor, usize, usize, usize),
    pub visit_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_pointer_2: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_custom_weak_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_ephemeron: unsafe fn(*mut UpdatePointersVisitor, usize, i32, usize, usize),
    pub visit_code_target: unsafe fn(*mut UpdatePointersVisitor, usize, *mut RelocInfo),
    pub visit_embedded_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, *mut RelocInfo),
    pub visit_external_reference: unsafe fn(*mut UpdatePointersVisitor, usize, *mut RelocInfo),
    pub visit_internal_reference: unsafe fn(*mut UpdatePointersVisitor, usize, *mut RelocInfo),
    pub visit_off_heap_target: unsafe fn(*mut UpdatePointersVisitor, usize, *mut RelocInfo),
    pub visit_external_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, ExternalPointerSlot),
    pub visit_cpp_heap_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_trusted_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, TrustedPointerSlot, i32),
    pub visit_protected_pointer: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_protected_pointer_2: unsafe fn(*mut UpdatePointersVisitor, usize, usize),
    pub visit_trusted_pointer_table_entry: unsafe fn(*mut UpdatePointersVisitor, usize, TrustedPointerSlot),
    pub visit_js_dispatch_table_entry: unsafe fn(*mut UpdatePointersVisitor, usize, u32),
    pub visit_js_dispatch_table_entry_2: unsafe fn(*mut UpdatePointersVisitor, usize, u32),
    pub visit_map_pointer: unsafe fn(*mut UpdatePointersVisitor, usize),
    pub visit_root_pointers: unsafe fn(*mut UpdatePointersVisitor, i32, *const i8, usize, usize),
    pub visit_compressed_root_pointers: unsafe fn(*mut UpdatePointersVisitor, i32, *const i8, usize, usize),
}

impl rt::Destroy for UpdatePointersVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut UpdatePointersVisitor) { UpdatePointersVisitor::destroy(&*this) }
}

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn copy_to_read_only_heap(
        isolate: Ptr<Isolate>,
        promotees: Ptr<vector<TaggedHeapObject, allocator<TaggedHeapObject>>>,
        moves: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    ) {
        let rospace = isolate.heap_mut().read_only_space();
        for mut src in rt::values(promotees.begin().__i, promotees.end().__i) {
            let size = src.safe_size();
            let mut dst =
                rospace.allocate_raw(*size.value() as i32, AllocationAlignment::TaggedAligned).to_object_checked();
            Heap::copy_block(dst.address(), src.address(), size);
            moves.emplace::<Ptr<TaggedHeapObject>, Ptr<TaggedHeapObject>, TaggedHeapObject>(src.p(), dst.p());
            if V8_FLAGS.trace_read_only_promotion_verbose.to_value() {
                Self::log_promoted_object(src, dst);
            }
        }
    }

    #[inline]
    pub unsafe fn update_pointers(
        isolate: Ptr<Isolate>,
        safepoint_scope: Ptr<SafepointScope>,
        moves: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    ) {
        let heap = isolate.heap_mut();
        let _unseal_scope =
            rt::scoped(UnsealReadOnlySegmentScope::new(isolate.external_pointer_table().base.base.base.base.p()));
        rt::object!(v = UpdatePointersVisitor::construct(isolate, moves));
        // Iterate all roots.
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                isolate.heap_mut(),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        heap.iterate_roots(
            v.cast::<u8>().add(size_of::<ObjectVisitor>()).cast(),
            <EnumSet<SkipRoot>>::new(),
            IterateRootsMode::MainIsolate,
        );
        // Iterate all objects on the mutable heap.
        // We assume that a full and precise GC has reclaimed all dead objects
        // and therefore that no filtering of unreachable objects is required here.
        rt::object!(
            it = HeapObjectIterator::construct_with_safepoint_scope(
                heap,
                safepoint_scope,
                HeapObjectsFiltering::NoFiltering
            )
        );
        let mut o = it.next();
        while !o.is_null() {
            visit_object(isolate, o, v.cast());
            o = it.next();
        }
        // Iterate all objects we just copied into RO space.
        let begin = moves.begin();
        let end = moves.end();
        while !eq_hash_const_iterator(begin, end) {
            let dst = begin.deref().second;
            visit_object(isolate, dst, v.cast());
            begin.inc();
        }
        v.zap_old_code_pointer_table_entries();
        // Iterate all entries in the JSDispatchTable as they could contain
        // pointers to promoted Code objects.
        let jdt = isolate.js_dispatch_table();
        jdt.iterate_active_entries_in(heap.js_dispatch_table_space(), move |handle: JSDispatchHandle| {
            let old_code = jdt.get_code(handle);
            let it = moves.find(old_code.base.p());
            if eq_hash_const_iterator(it, moves.end()) {
                return;
            }
            let new_code = it.second;
            check!(is_code_heap_object(new_code), c"IsCode(new_code)");
            // TODO(saelo): is it worth logging something in this case?
            jdt.set_code_no_write_barrier(handle, trusted_cast::<Code, HeapObject, _, _>(new_code), isolate);
        });
        // Note the we should technically also update the entries in the
        // read_only_js_dispatch_table_space but it's currently not needed as we
        // won't be accessing them.
    }

    #[inline]
    pub unsafe fn delete_dead_objects(
        isolate: Ptr<Isolate>,
        safepoint_scope: Ptr<SafepointScope>,
        moves: Ptr<unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>>,
    ) {
        // After moving a source object to a new destination, overwrite the source
        // memory with a filler. This is needed for moved objects that are verified
        // by the heap verifier to have a 1-1 relation with some other object (e.g.
        // objects related to trusted space). The verifier won't compute liveness
        // and instead just iterates linearly over pages. Without this change the
        // verifier would fail on this now-dead object.
        let begin = moves.begin();
        let end = moves.end();
        while !eq_hash_const_iterator(begin, end) {
            let src = begin.deref().first;
            check!(!HeapLayout::in_read_only_space(src), c"!HeapLayout::InReadOnlySpace(src)");
            isolate.heap_mut().create_filler_object_at(
                src.address(),
                src.size(),
                ClearFreedMemoryMode::new(false),
                optional_2::new(),
            );
            begin.inc();
        }
    }
}

impl UpdatePointersVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.promoted_code_to_handle.destroy_2();
        self.code_pointer_moves.destroy_2();
        self.promoted_objects.destroy();
        rt::base_after!(self.p(), ObjectVisitor, RootVisitor).destroy();
        ObjectVisitor::destroy(self);
    }
}

pub static UPDATE_POINTERS_VISITOR_VTABLE: rt::Const<(
    rt::VTable<UpdatePointersVisitorVtable>,
    rt::VTable<RootVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UpdatePointersVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers_compressed_object_slot(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                (*p0).visit_pointers(rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                (*p0).visit_instruction_stream_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointers(
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_pointer_compressed_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_custom_weak_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_ephemeron(
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_code_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_embedded_pointer(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_external_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_internal_reference(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_off_heap_target(rt::same_bytes(p1), Ptr::new(p2))
            },
            visit_external_pointer: |p0, p1, p2| unsafe { (*p0).visit_external_pointer(rt::same_bytes(p1), p2) },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_cpp_heap_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_trusted_pointer(rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_protected_pointer(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_protected_pointer_protected_maybe_object_slot(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                (*p0).visit_trusted_pointer_table_entry(rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor).visit_js_dispatch_table_entry(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut ObjectVisitor)
                    .visit_js_dispatch_table_entry_instruction_stream(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_map_pointer: |p0, p1| unsafe { (*p0).visit_map_pointer(rt::same_bytes(p1)) },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                (*p0).visit_compressed_root_pointers(
                    Root::from_raw(p1),
                    Ptr::new(p2),
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UpdatePointersVisitor, base_root_visitor) as isize),
        type_info: ptr::null(),
        slots: RootVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                    .cast::<UpdatePointersVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                    .cast::<UpdatePointersVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                    .cast::<UpdatePointersVisitor>()
                    .visit_root_pointers(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3), rt::same_bytes(p4))
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                (*p0).visit_root_pointer(Root::from_raw(p1), Ptr::new(p2), rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                    .cast::<UpdatePointersVisitor>()
                    .visit_compressed_root_pointers(
                        Root::from_raw(p1),
                        Ptr::new(p2),
                        rt::same_bytes(p3),
                        rt::same_bytes(p4),
                    )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                (*p0).visit_running_code(rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { (*p0).synchronize(SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { (*p0).collector() as i32 },
        },
    },
));

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn log_promoted_object(src: TaggedHeapObject, dst: TaggedHeapObject) {
        print_str(
            print_str(
                print_str(cout.p(), c"ro-promotion: promoted object {from ".p())
                    .shl_void(Ptr::new(src.base.ptr() as *mut rt::c_void)),
                c" to ".p(),
            )
            .shl_void(Ptr::new(dst.base.ptr() as *mut rt::c_void)),
            c"}\n".p(),
        );
    }

    #[inline]
    pub unsafe fn log_promoted_code_pointer_table_entry(code: Tagged<Code>, old_handle: u32, new_handle: u32) {
        print_str(
            print_as_hex(
                print_str(
                    print_as_hex(
                        print_str(
                            print_str(cout.p(), c"ro-promotion: promoted code pointer table entry {code ".p())
                                .shl_void(Ptr::new(code.base.base.ptr() as *mut rt::c_void)),
                            c" slot ".p(),
                        ),
                        Ptr::to(&mut AsHex::new(old_handle as usize, 8, true)),
                    ),
                    c" to ".p(),
                ),
                Ptr::to(&mut AsHex::new(new_handle as usize, 8, true)),
            ),
            c"}\n".p(),
        );
    }
}

impl ReadOnlyPromotion {
    pub unsafe fn promote(
        isolate: Ptr<Isolate>,
        safepoint_scope: Ptr<SafepointScope>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        // Visit the mutable heap and determine the set of objects that can be
        // promoted to RO space.
        rt::object!(vector<TaggedHeapObject, allocator<TaggedHeapObject>>, mut promotees = Committee::determine_promotees_isolate(isolate, *no_gc, safepoint_scope));
        // Physically copy promotee objects to RO space and track all object moves.
        rt::scoped!(unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>, moves = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::new());
        ReadOnlyPromotionImpl::copy_to_read_only_heap(isolate, promotees.p(), moves.p());
        // Update all references to moved objects to point at their new location in
        // RO space.
        ReadOnlyPromotionImpl::update_pointers(isolate, safepoint_scope, moves.p());
        ReadOnlyPromotionImpl::delete_dead_objects(isolate, safepoint_scope, moves.p());
    }
}
