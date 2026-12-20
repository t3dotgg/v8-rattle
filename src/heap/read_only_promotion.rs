// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-promotion.cc, src/heap/read-only-promotion.h

use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_internal::{CppHeapPointerTagRange, ExternalPointerTag, NULL_TRUSTED_POINTER_HANDLE};
use crate::lib::hash_table;
use crate::lib::hash_table::{
    HashNodeHeapObject, HashNodeU32U32, __hash_const_iterator, __hash_iterator, __hash_node, ne_hash_const_iterator,
};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::unordered_map::{
    UnorderedMapU32U32, UnorderedMapU32Usize, __hash_map_const_iterator, __hash_map_iterator, eq,
    eq_hash_const_iterator, unordered_map,
};
use crate::lib::unordered_set::UnorderedSetKeyEqualSafe;
use crate::lib::vector::vector;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{check, check_eq_3, check_ne, check_with_msg, v8_fatal};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, JSDispatchHandle, SafeHeapObjectSize, SharedFlag};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationAlignment, AllocationType, HeapObjectReferenceType, PtrComprCageBase, TrustedPointerMode,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::heap::{
    EmbedderStackStateOrigin, EmbedderStackStateScope, Heap, HeapObjectIterator, HeapObjectsFiltering,
    IterateRootsMode, SkipRoot,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::SafepointScope;
use crate::src::heap::visit_object::visit_object;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{cast, is_2, trusted_cast, try_cast};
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
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::{CastTraitsCode, KeyEqualSafe, Object, ObjectHasher, print_instance_type};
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
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::segmented_table::UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{CODE_TRUSTED_POINTER_TAG, trusted_pointer_tag_from_instance_type};
use crate::src::utils::ostreams::{AsHex, print_as_hex};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotion {
    pub _empty: u8,
}

pub unsafe fn contains(s: *const UnorderedSetKeyEqualSafe, o: TaggedHeapObject) -> bool {
    UnorderedSetKeyEqualSafe::count(s, &raw const o) != 0
}

pub unsafe fn contains_unordered_map(
    s: *const unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    o: TaggedHeapObject,
) -> bool {
    unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::count(s, &raw const o) != 0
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
    pub isolate: *mut Isolate,
    pub ref_encoder: ExternalReferenceEncoder,
    pub promo_accepted: UnorderedSetKeyEqualSafe,
    pub promo_rejected: UnorderedSetKeyEqualSafe,
    pub promo_deferred: UnorderedSetKeyEqualSafe,
}

impl Committee {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedSetKeyEqualSafe::destroy(&raw mut (*this).promo_deferred);
        UnorderedSetKeyEqualSafe::destroy(&raw mut (*this).promo_rejected);
        UnorderedSetKeyEqualSafe::destroy(&raw mut (*this).promo_accepted);
    }
}

/// Recurses into all tagged slots of an object and tracks whether predicates
/// failed on any part of the subgraph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CandidateVisitor {
    pub base: ObjectVisitor,
    pub committee: *mut Committee,
    pub accepted_subgraph: *mut UnorderedSetKeyEqualSafe,
    pub visited: *mut UnorderedSetKeyEqualSafe,
    pub promotees: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
    pub maybe_host: optional<TaggedHeapObject>,
    pub first_rejected_slot_offset: i32,
}

impl CandidateVisitor {
    #[inline]
    pub unsafe fn new(
        committee: *mut Committee,
        accepted_subgraph: *mut UnorderedSetKeyEqualSafe,
        visited: *mut UnorderedSetKeyEqualSafe,
        promotees: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
        maybe_host: optional<TaggedHeapObject>,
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
        this.base.vptr = rt::table!(CANDIDATE_VISITOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn first_rejected_slot_offset(this: *const Self) -> i32 { (*this).first_rejected_slot_offset }

    #[inline]
    pub unsafe fn all_slots_are_promo_candidates(this: *const Self) -> bool { (*this).first_rejected_slot_offset == -1 }

    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        if !Self::all_slots_are_promo_candidates(this) {
            return;
        }
        let mut slot = start;
        while slot.base.lt(end.base) {
            'next: {
                let maybe_object =
                    slot.load_with_cage_base(PtrComprCageBase::from_isolate((*(*this).committee).isolate));
                let mut heap_object = TaggedHeapObject::new();
                if !maybe_object.base.get_heap_object_with_result_weak(&raw mut heap_object) {
                    break 'next;
                }
                if !Committee::evaluate_subgraph(
                    (*this).committee,
                    optional::<TaggedHeapObject>::from_v_ref(host),
                    heap_object,
                    (*this).accepted_subgraph,
                    (*this).visited,
                    (*this).promotees,
                ) {
                    (*this).first_rejected_slot_offset = slot.base.address().wrapping_sub(host.address()) as i32;
                    return;
                }
            }
            SlotBase::<CompressedMaybeObjectSlot, u32, 4>::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot.base, 0);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers(
            this,
            host,
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        let slot = HeapObject::raw_maybe_weak_field(host.arrow(), offset_of!(HeapObject, map) as i32);
        Self::visit_pointers(this, host, slot, slot.base.add(1));
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if !Self::all_slots_are_promo_candidates(this) {
            return;
        }
        let handle = slot.relaxed_load_handle();
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let isolate = (*(*this).committee).isolate;
        let tpt = IsolateForSandbox::get_trusted_pointer_table_for(
            &mut IsolateForSandbox::new::<Isolate>(isolate),
            slot.tag_range(),
        );
        let obj_addr = TrustedPointerTable::get(tpt, handle, slot.tag_range());
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(obj_addr));
        if !Committee::evaluate_subgraph(
            (*this).committee,
            optional::<TaggedHeapObject>::from_v_ref(host),
            heap_object,
            (*this).accepted_subgraph,
            (*this).visited,
            (*this).promotees,
        ) {
            (*this).first_rejected_slot_offset = slot.base.address().wrapping_sub(host.address()) as i32;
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
        ret: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
        isolate: *mut Isolate,
        no_gc: DisallowGarbageCollection,
        safepoint_scope: *const SafepointScope,
    ) {
        {
            rt::temp!(t, Self);
            Self::construct(t.p(), isolate);
            Self::determine_promotees(ret, t.live(), safepoint_scope);
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        ExternalReferenceEncoder::construct(&raw mut (*this).ref_encoder, isolate);
        (*this).promo_accepted = UnorderedSetKeyEqualSafe::new();
        (*this).promo_rejected = UnorderedSetKeyEqualSafe::new();
        (*this).promo_deferred = UnorderedSetKeyEqualSafe::new();
    }

    #[inline]
    pub unsafe fn determine_promotees(
        ret: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
        this: *mut Self,
        safepoint_scope: *const SafepointScope,
    ) {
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
                Isolate::heap_mut((*this).isolate),
                safepoint_scope,
                HeapObjectsFiltering::NoFiltering
            )
        );
        let mut o = HeapObjectIterator::next(it);
        while !o.is_null() {
            'next: {
                // Note that cycles prevent us from promoting/rejecting each subgraph as
                // we visit it, since locally we cannot determine whether the deferred
                // decision on the 'cycle object' will be 'promote' or 'reject'. This
                // could be solved if necessary (with more complex code), but for now
                // there are no performance issues.
                rt::scoped!(UnorderedSetKeyEqualSafe, accepted_subgraph = UnorderedSetKeyEqualSafe::new()); // Either all are accepted or none.
                rt::scoped!(vector<TaggedHeapObject, allocator<TaggedHeapObject>>, accepted_subgraph_list = vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::new());
                rt::scoped!(UnorderedSetKeyEqualSafe, visited = UnorderedSetKeyEqualSafe::new()); // Cycle detection.
                if !Self::evaluate_subgraph(
                    this,
                    optional::<TaggedHeapObject>::from_nullopt_t(NULLOPT),
                    o,
                    &raw mut accepted_subgraph,
                    &raw mut visited,
                    &raw mut accepted_subgraph_list,
                ) {
                    break 'next;
                }
                if UnorderedSetKeyEqualSafe::empty(&raw const accepted_subgraph) {
                    break 'next;
                }
                if V8_FLAGS.trace_read_only_promotion.to_bool() {
                    Self::log_accepted_promotion_set(&raw const accepted_subgraph);
                }
                UnorderedSetKeyEqualSafe::insert_copy_with_last_heap_object(
                    &raw mut (*this).promo_accepted,
                    UnorderedSetKeyEqualSafe::begin_mut(&raw mut accepted_subgraph),
                    UnorderedSetKeyEqualSafe::end_mut(&raw mut accepted_subgraph),
                );
                vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::insert_copy_with_last(
                    &raw mut promo_accepted_list,
                    __wrap_iter::<*const TaggedHeapObject>::from_ptr(vector::<
                        TaggedHeapObject,
                        allocator<TaggedHeapObject>,
                    >::end_mut(
                        &raw mut promo_accepted_list
                    )),
                    vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::begin_mut(&raw mut accepted_subgraph_list),
                    vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::end_mut(&raw mut accepted_subgraph_list),
                );
            }
            o = HeapObjectIterator::next(it);
        }
        if V8_FLAGS.trace_read_only_promotion.to_bool() {
            let mut begin = UnorderedSetKeyEqualSafe::begin_mut(&raw mut (*this).promo_deferred);
            let end = UnorderedSetKeyEqualSafe::end_mut(&raw mut (*this).promo_deferred);
            while ne_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(begin, end) {
                let mut o = *begin.deref();
                Self::log_rejected_promotion_for_no_matching_host(this, o);
                __hash_const_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::inc(&raw mut begin);
            }
        }
        // Remove duplicates from the promo_accepted_list. Note we have to jump
        // through these hoops in order to preserve deterministic ordering
        // (otherwise simply using the promo_accepted set would be sufficient).
        rt::scoped!(UnorderedSetKeyEqualSafe, seen_promotees = UnorderedSetKeyEqualSafe::new());
        *ret = vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::new();
        let _promotees = rt::guard(ret);
        vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::reserve(
            ret,
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::size(&raw const promo_accepted_list),
        );
        for o in rt::values(
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::begin_mut(&raw mut promo_accepted_list).__i,
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::end_mut(&raw mut promo_accepted_list).__i,
        ) {
            if contains(&raw const seen_promotees, o) {
                continue;
            }
            UnorderedSetKeyEqualSafe::insert_copy(&raw mut seen_promotees, &raw const o);
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::push_back_copy(ret, o);
        }
        check_eq_3!(
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::size(ret),
            UnorderedSetKeyEqualSafe::size(&raw const (*this).promo_accepted),
            c"promotees.size() == promo_accepted_.size()"
        );
        core::mem::forget(_promotees);
    }

    /// Returns `false` if the subgraph rooted at `o` is rejected.
    /// Returns `true` if it is accepted, or if we've reached a cycle and `o`
    /// will be processed further up the callchain.
    #[inline]
    pub unsafe fn evaluate_subgraph(
        this: *mut Self,
        maybe_host: optional<TaggedHeapObject>,
        o: TaggedHeapObject,
        accepted_subgraph: *mut UnorderedSetKeyEqualSafe,
        visited: *mut UnorderedSetKeyEqualSafe,
        promotees: *mut vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
    ) -> bool {
        if HeapLayout::in_read_only_space(o) {
            return true;
        }
        if contains(&raw const (*this).promo_rejected, o) {
            return false;
        }
        if contains(&raw const (*this).promo_accepted, o) {
            return true;
        }
        if contains(visited, o) {
            return true;
        }
        UnorderedSetKeyEqualSafe::insert_copy(visited, &raw const o);
        let recommendation = Self::get_promo_recommendation(this, (*this).isolate, o);
        match recommendation {
            PromoRecommendation::Promote => {}
            PromoRecommendation::Reject => {
                let parts = UnorderedSetKeyEqualSafe::insert_copy(&raw mut (*this).promo_rejected, &raw const o);
                let inserted = &raw const parts.second;
                if V8_FLAGS.trace_read_only_promotion.to_bool() && *inserted {
                    Self::log_rejected_promotion_for_failed_predicate(o);
                }
                return false;
            }
            PromoRecommendation::MatchHost => {
                if !maybe_host.base.base.base.base.base.has_value() {
                    // We've met this object during regular heap iteration and don't know
                    // yet how it's used. Postpone the decision for later.
                    UnorderedSetKeyEqualSafe::insert_copy(&raw mut (*this).promo_deferred, &raw const o);
                    UnorderedSetKeyEqualSafe::erase_k(visited, &raw const o);
                    return false;
                }
                // This object is referenced by another promotion candidate, so
                // let this one be promoted too.
                UnorderedSetKeyEqualSafe::erase_k(&raw mut (*this).promo_deferred, &raw const o);
            }
        }
        // Recurse into outgoing pointers.
        let mut v = CandidateVisitor::new(this, accepted_subgraph, visited, promotees, maybe_host);
        visit_object((*this).isolate, o, &raw mut v as *mut ObjectVisitor);
        if !CandidateVisitor::all_slots_are_promo_candidates(&raw const v) {
            let parts = UnorderedSetKeyEqualSafe::insert_copy(&raw mut (*this).promo_rejected, &raw const o);
            let inserted = &raw const parts.second;
            if V8_FLAGS.trace_read_only_promotion.to_bool() && *inserted {
                Self::log_rejected_promotion_for_invalid_subgraph(
                    this,
                    o,
                    CandidateVisitor::first_rejected_slot_offset(&raw const v),
                );
            }
            let mut info = <Tagged<TemplateInfo>>::new();
            if try_cast::<TaggedHeapObject, Tagged<TemplateInfo>, TemplateInfo, HeapObject, (), (), (), (), (), (), false>(
                o,
                &raw mut info,
            ) {
                check_with_msg!(!TemplateInfo::should_promote_to_read_only(info.arrow()), c"v8::Template was asked to be promoted to read only space but it wasn't possible. Use --trace-read-only-promotion for debugging.");
            }
            return false;
        }
        UnorderedSetKeyEqualSafe::insert_copy(accepted_subgraph, &raw const o);
        vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::push_back_copy(promotees, o);
        // Some sanity checks for general-purpose objects (they should be included
        // only as a part of expected hosts).
        true
    }

    // TODO(jgruber): Don't forget to extend ReadOnlyPromotionImpl::verify when
    // adding new object types here.

    #[inline]
    pub unsafe fn get_promo_recommendation(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: TaggedHeapObject,
    ) -> PromoRecommendation {
        let itype = Map::instance_type(HeapObject::map(o.arrow()).arrow());
        // if { ... } else
        if is_access_check_info(itype) {
            Self::get_promo_recommendation_access_check_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<AccessCheckInfo>, AccessCheckInfo, HeapObject>(o),
            )
        } else if is_accessor_info(itype) {
            Self::get_promo_recommendation_accessor_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<AccessorInfo>, AccessorInfo, HeapObject>(o),
            )
        } else if is_array_list(itype) {
            Self::get_promo_recommendation_array_list(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<ArrayList>, ArrayList, HeapObject>(o),
            )
        } else if is_code(itype) {
            Self::get_promo_recommendation_code(
                committee,
                isolate,
                trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(o),
            )
        } else if is_code_wrapper(itype) {
            Self::get_promo_recommendation_code_wrapper(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<CodeWrapper>, CodeWrapper, HeapObject>(o),
            )
        } else if is_js_external_object(itype) {
            Self::get_promo_recommendation_js_external_object(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<JSExternalObject>, JSExternalObject, HeapObject>(o),
            )
        } else if is_object_template_info(itype) {
            Self::get_promo_recommendation_object_template_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<ObjectTemplateInfo>, ObjectTemplateInfo, HeapObject>(o),
            )
        } else if is_function_template_info(itype) {
            Self::get_promo_recommendation_function_template_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateInfo>, FunctionTemplateInfo, HeapObject>(o),
            )
        } else if is_function_template_rare_data(itype) {
            Self::get_promo_recommendation_function_template_rare_data(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<FunctionTemplateRareData>, FunctionTemplateRareData, HeapObject>(o),
            )
        } else if is_interceptor_info(itype) {
            Self::get_promo_recommendation_interceptor_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<InterceptorInfo>, InterceptorInfo, HeapObject>(o),
            )
        } else if is_scope_info(itype) {
            Self::get_promo_recommendation_scope_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<ScopeInfo>, ScopeInfo, HeapObject>(o),
            )
        } else if is_shared_function_info(itype) {
            Self::get_promo_recommendation_shared_function_info(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<SharedFunctionInfo>, SharedFunctionInfo, HeapObject>(o),
            )
        } else if is_symbol(itype) {
            Self::get_promo_recommendation_symbol(
                committee,
                isolate,
                cast::<TaggedHeapObject, Tagged<Symbol>, Symbol, HeapObject>(o),
            )
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_access_check_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<AccessCheckInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_accessor_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<AccessorInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_array_list(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<ArrayList>,
    ) -> PromoRecommendation {
        PromoRecommendation::MatchHost
    }

    /// Promote v8::External only if it's used by a v8::Template that was
    /// explicitly requested to be promoted to RO space.
    #[inline]
    pub unsafe fn get_promo_recommendation_js_external_object(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<JSExternalObject>,
    ) -> PromoRecommendation {
        // Promote v8::External only if it's used by a v8::Template that was
        // explicitly requested to be promoted to RO space.
        PromoRecommendation::MatchHost
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_function_template_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<FunctionTemplateInfo>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::FunctionTemplate::seal_and_prepare_for_promotion_to_read_only(..).
        if TemplateInfo::should_promote_to_read_only(o.arrow() as *const TemplateInfo) {
            PromoRecommendation::Promote
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_function_template_rare_data(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<FunctionTemplateRareData>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_code(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<Code>,
    ) -> PromoRecommendation {
        if Builtins::kCodeObjectsAreInROSpace && Code::is_builtin(o.arrow()) {
            PromoRecommendation::Promote
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_code_wrapper(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<CodeWrapper>,
    ) -> PromoRecommendation {
        Self::get_promo_recommendation_code(
            committee,
            isolate,
            CodeWrapper::code(o.arrow(), IsolateForSandbox::new::<Isolate>(isolate)),
        )
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_interceptor_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<InterceptorInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_object_template_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<ObjectTemplateInfo>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::ObjectTemplate::seal_and_prepare_for_promotion_to_read_only(..).
        if TemplateInfo::should_promote_to_read_only(o.arrow() as *const TemplateInfo) {
            PromoRecommendation::Promote
        } else {
            PromoRecommendation::Reject
        }
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_scope_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<ScopeInfo>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_shared_function_info(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<SharedFunctionInfo>,
    ) -> PromoRecommendation {
        // Only internal SFIs are guaranteed to remain immutable.
        if SharedFunctionInfo::has_script(o.arrow(), ACQUIRE_LOAD) {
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
        if SharedFunctionInfo::has_builtin_id(o.arrow())
            && SharedFunctionInfo::builtin_id(o.arrow()) != builtin::Illegal
        {
            // Any uncompiled builtin SFI must have a script and have been rejected
            // above.
            check_ne!(
                SharedFunctionInfo::builtin_id(o.arrow()),
                builtin::CompileLazy,
                c"o->builtin_id() != Builtin::kCompileLazy"
            );
            return PromoRecommendation::Promote;
        }
        // Api functions are good candidates for promotion.
        if SharedFunctionInfo::is_api_function(o.arrow()) {
            return PromoRecommendation::Promote;
        }
        PromoRecommendation::Reject
    }

    #[inline]
    pub unsafe fn get_promo_recommendation_symbol(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged<Symbol>,
    ) -> PromoRecommendation {
        PromoRecommendation::Promote
    }
}

impl CandidateVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectVisitor::destroy(this as *mut ObjectVisitor); }
}

pub static CANDIDATE_VISITOR_VTABLE: rt::Const<(rt::VTable<CandidateVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CandidateVisitorVtable {
        destroy: CandidateVisitor::destroy,
        delete: |p0| unsafe {
            CandidateVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_pointers: |p0, p1, p2, p3| unsafe {
            CandidateVisitor::visit_pointers_compressed_object_slot(
                p0,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointers_2: |p0, p1, p2, p3| unsafe {
            CandidateVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
        },
        visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
            CandidateVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
            ObjectVisitor::visit_custom_weak_pointers(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
                rt::same_bytes(p3),
            )
        },
        visit_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_custom_weak_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_custom_weak_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
            ObjectVisitor::visit_ephemeron(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                p2,
                rt::same_bytes(p3),
                rt::same_bytes(p4),
            )
        },
        visit_code_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_code_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_embedded_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_embedded_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_internal_reference: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_off_heap_target: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_external_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_external_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
            CandidateVisitor::visit_trusted_pointer(p0, rt::same_bytes(p1), p2, TrustedPointerMode::from_raw(p3))
        },
        visit_protected_pointer: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
        },
        visit_protected_pointer_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_trusted_pointer_table_entry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
        },
        visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
            ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                p0 as *mut ObjectVisitor,
                rt::same_bytes(p1),
                rt::same_bytes(p2),
            )
        },
        visit_map_pointer: |p0, p1| unsafe { CandidateVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
    },
},));

impl Committee {
    #[inline]
    pub unsafe fn log_accepted_promotion_set(os: *const UnorderedSetKeyEqualSafe) {
        print_str(cout.p(), c"ro-promotion: accepted set {".as_ptr());
        let mut begin = UnorderedSetKeyEqualSafe::begin(os);
        let end = UnorderedSetKeyEqualSafe::end(os);
        while ne_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(begin, end) {
            let o = *begin.deref();
            print_str(ostream::shl_void(cout.p(), o.base.ptr() as *mut rt::c_void), c", ".as_ptr());
            __hash_const_iterator::<*mut __hash_node<TaggedHeapObject, TaggedHeapObject>>::inc(&raw mut begin);
        }
        print_str(cout.p(), c"}\n".as_ptr());
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_failed_predicate(o: TaggedHeapObject) {
        print_str(
            print_str(
                print_instance_type(
                    print_str(
                        ostream::shl_void(
                            print_str(cout.p(), c"ro-promotion: rejected due to failed predicate ".as_ptr()),
                            o.base.ptr() as *mut rt::c_void,
                        ),
                        c" (".as_ptr(),
                    ),
                    Map::instance_type(HeapObject::map(o.arrow()).arrow()),
                ),
                c")".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_no_matching_host(this: *mut Self, o: TaggedHeapObject) {
        print_str(
            print_str(
                print_instance_type(
                    print_str(
                        ostream::shl_void(
                            print_str(
                                cout.p(),
                                c"ro-promotion: rejected because it wasn't included into any accepted set ".as_ptr(),
                            ),
                            o.base.ptr() as *mut rt::c_void,
                        ),
                        c" (".as_ptr(),
                    ),
                    Map::instance_type(HeapObject::map(o.arrow()).arrow()),
                ),
                c")".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_rejected_promotion_for_invalid_subgraph(
        this: *mut Self,
        o: TaggedHeapObject,
        first_rejected_slot_offset: i32,
    ) {
        print_str(
            ostream::shl_i32(
                print_str(
                    print_str(
                        print_instance_type(
                            print_str(
                                ostream::shl_void(
                                    print_str(cout.p(), c"ro-promotion: rejected due to rejected subgraph ".as_ptr()),
                                    o.base.ptr() as *mut rt::c_void,
                                ),
                                c" (".as_ptr(),
                            ),
                            Map::instance_type(HeapObject::map(o.arrow()).arrow()),
                        ),
                        c")".as_ptr(),
                    ),
                    c" at slot offset ".as_ptr(),
                ),
                first_rejected_slot_offset,
            ),
            c" ".as_ptr(),
        );
        let slot = HeapObject::raw_maybe_weak_field(o.arrow(), first_rejected_slot_offset);
        let maybe_object = slot.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
        let mut heap_object = TaggedHeapObject::new();
        if maybe_object.base.get_heap_object_with_result_weak(&raw mut heap_object) {
            print_str(
                print_str(
                    print_instance_type(
                        print_str(
                            ostream::shl_void(cout.p(), heap_object.base.ptr() as *mut rt::c_void),
                            c" (".as_ptr(),
                        ),
                        Map::instance_type(HeapObject::map(heap_object.arrow()).arrow()),
                    ),
                    c")".as_ptr(),
                ),
                c"\n".as_ptr(),
            );
        } else {
            print_str(cout.p(), c"<cleared weak object>\n".as_ptr());
        }
    }
}

impl rt::Destroy for Committee {
    #[inline(always)]
    unsafe fn destroy(this: *mut Committee) { Committee::destroy(this) }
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
    pub isolate: *mut Isolate,
    pub moves: *const unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    pub promoted_objects: UnorderedSetKeyEqualSafe,
    pub code_pointer_moves: UnorderedMapU32U32,
    pub promoted_code_to_handle: UnorderedMapU32Usize,
}

impl UpdatePointersVisitor {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        moves: *const unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    ) {
        *(this as *mut ObjectVisitor) = ObjectVisitor::new();
        *rt::base_after::<ObjectVisitor, _, RootVisitor>(this) = RootVisitor::new();
        (*this).base_object_visitor.vptr = rt::table!(UPDATE_POINTERS_VISITOR_VTABLE);
        (*this).base_root_visitor.vptr = rt::table!(UPDATE_POINTERS_VISITOR_VTABLE, 1);
        (*this).isolate = isolate;
        (*this).moves = moves;
        (*this).promoted_objects = UnorderedSetKeyEqualSafe::new();
        (*this).code_pointer_moves = UnorderedMapU32U32::new();
        (*this).promoted_code_to_handle = UnorderedMapU32Usize::new();
        let mut begin =
            unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::begin((*this).moves);
        let end = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end((*this).moves);
        while !eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(begin, end) {
            let mut dst = (*begin.deref()).second;
            UnorderedSetKeyEqualSafe::emplace::<*mut TaggedHeapObject, TaggedHeapObject>(
                &raw mut (*this).promoted_objects,
                &raw mut dst,
            );
            if is_exposed_trusted_object(dst) {
                Self::promote_trusted_pointer_entry_for(
                    this,
                    trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
                        dst,
                    ),
                );
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeHeapObject>>::inc(&raw mut begin);
        }
    }

    /// The RootVisitor interface.
    #[inline]
    pub unsafe fn visit_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::process_slot(this, root, slot);
            SlotBase::<FullObjectSlot, usize, 8>::post_inc::<{ SLOT_DATA_SIZE_USIZE }>(&raw mut slot.base, 0);
        }
    }

    /// The ObjectVisitor interface.
    #[inline]
    pub unsafe fn visit_pointers(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.lt(end.base) {
            Self::process_slot_heap_object(this, host, slot);
            SlotBase::<CompressedMaybeObjectSlot, u32, 4>::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot.base, 0);
        }
    }

    #[inline]
    pub unsafe fn visit_pointers_compressed_object_slot(
        this: *mut Self,
        host: TaggedHeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::visit_pointers(
            this,
            host,
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::from_slot_base::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn visit_instruction_stream_pointer(this: *mut Self, host: Tagged<Code>, slot: InstructionStreamSlot) {
        // InstructionStream objects never move to RO space.
    }

    #[inline]
    pub unsafe fn visit_map_pointer(this: *mut Self, host: TaggedHeapObject) {
        Self::process_slot_heap_object(
            this,
            host,
            HeapObject::raw_maybe_weak_field(host.arrow(), offset_of!(HeapObject, map) as i32),
        );
    }

    #[inline]
    pub unsafe fn visit_external_pointer(this: *mut Self, host: TaggedHeapObject, mut slot: ExternalPointerSlot) {
        if hash_table::eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            UnorderedSetKeyEqualSafe::find_mut(&raw mut (*this).promoted_objects, &raw const host),
            UnorderedSetKeyEqualSafe::end_mut(&raw mut (*this).promoted_objects),
        ) {
            return;
        }
        // If we reach here, `host` is a moved object with external pointer slots
        // located in RO space. To preserve the 1:1 relation between slots and
        // table entries, allocate a new entry (in
        // read_only_external_pointer_space) now.
        let slot_value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new::<Isolate>((*this).isolate));
        // `slot` can have a tag range, but for slot.init below we need an exact
        // tag. Therefore we load the actual tag of the slot. However, we do that
        // only if there is actually a value stored in the slot. If not, then the
        // slot is uninitialized, and so far code with tag ranges only handles
        // initialized slots. Therefore we can use the exact tag of the slot.
        let tag: ExternalPointerTag = if slot_value != 0 {
            ExternalPointerSlot::load_tag(&raw mut slot, IsolateForSandbox::new::<Isolate>((*this).isolate))
        } else {
            slot.exact_tag()
        };
        ExternalPointerSlot::init(
            &raw mut slot,
            IsolateForSandbox::new::<Isolate>((*this).isolate),
            host,
            slot_value,
            tag,
        );
        if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
            Self::log_updated_external_pointer_table_entry(this, host, slot, slot_value);
        }
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        Self::visit_code_pointer(this, host, slot);
    }

    #[inline]
    pub unsafe fn visit_trusted_pointer_table_entry(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        Self::visit_code_pointer(this, host, slot);
    }

    #[inline]
    pub unsafe fn visit_compressed_root_pointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        // We shouldn't have moved any string table contents (which is what
        // OffHeapObjectSlot currently refers to).
        let mut slot = start;
        while slot.base.base.lt(end.base.base) {
            'next: {
                let o = slot.base.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
                if !is_heap_object(o) {
                    break 'next;
                }
                check!(
                    !contains_unordered_map(
                        (*this).moves,
                        cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(o)
                    ),
                    c"!Contains(*moves_, Cast<HeapObject>(o))"
                );
            }
            SlotBase::<OffHeapObjectSlot, u32, 4>::post_inc::<{ SLOT_DATA_SIZE_U32 }>(&raw mut slot.base.base, 0);
        }
    }

    #[inline]
    pub unsafe fn zap_old_code_pointer_table_entries(this: *mut Self) {
        let tpt = IsolateForSandbox::get_trusted_pointer_table_for(
            &mut IsolateForSandbox::new::<Isolate>((*this).isolate),
            CppHeapPointerTagRange::new(CODE_TRUSTED_POINTER_TAG),
        );
        let mut begin = UnorderedMapU32U32::begin_mut(&raw mut (*this).code_pointer_moves);
        let end = UnorderedMapU32U32::end_mut(&raw mut (*this).code_pointer_moves);
        while !eq::<u32, u32>(begin, end) {
            let old_handle = (*begin.deref()).first;
            TrustedPointerTable::zap(tpt, old_handle);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeU32U32>>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn process_slot(this: *mut Self, root: Root, slot: FullObjectSlot) {
        let old_slot_value_obj = slot.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
        if !is_heap_object(old_slot_value_obj) {
            return;
        }
        let old_slot_value = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(old_slot_value_obj);
        let it = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::find(
            (*this).moves,
            &raw const old_slot_value,
        );
        if eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            it,
            unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end((*this).moves),
        ) {
            return;
        }
        let new_slot_value = (*it.arrow()).second;
        slot.store(TaggedObject::from_tagged_impl(new_slot_value.base));
        if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
            Self::log_updated_pointer(this, root, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn process_slot_heap_object(this: *mut Self, host: TaggedHeapObject, slot: CompressedMaybeObjectSlot) {
        let old_value = slot.load_with_cage_base(PtrComprCageBase::from_isolate((*this).isolate));
        let mut old_slot_value = TaggedHeapObject::new();
        if !old_value.base.get_heap_object_with_result_weak(&raw mut old_slot_value) {
            return;
        }
        let it = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::find(
            (*this).moves,
            &raw const old_slot_value,
        );
        if eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            it,
            unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end((*this).moves),
        ) {
            return;
        }
        let new_slot_value = (*it.arrow()).second;
        slot.store(if old_value.base.is_weak_weak() { TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object_weak(make_weak_heap_object(new_slot_value)) } else { TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_heap_object(new_slot_value) });
        if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
            Self::log_updated_pointer_heap_object(this, host, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn visit_code_pointer(this: *mut Self, host: TaggedHeapObject, slot: TrustedPointerSlot) {
        let old_handle = slot.relaxed_load_handle();
        if old_handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let tpt = IsolateForSandbox::get_trusted_pointer_table_for(
            &mut IsolateForSandbox::new::<Isolate>((*this).isolate),
            slot.tag_range(),
        );
        let old_obj_addr = TrustedPointerTable::get(tpt, old_handle, slot.tag_range());
        let old_obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(TaggedObject::with_o(old_obj_addr));
        let it = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::find(
            (*this).moves,
            &raw const old_obj,
        );
        if !eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
            it,
            unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end((*this).moves),
        ) {
            let promoted_obj =
                trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
                    (*it.arrow()).second,
                );
            let it2 =
                UnorderedMapU32Usize::find_mut(&raw mut (*this).promoted_code_to_handle, &promoted_obj.base.address());
            if !eq::<usize, u32>(it2, UnorderedMapU32Usize::end_mut(&raw mut (*this).promoted_code_to_handle)) {
                let new_handle = (*it2.arrow()).second;
                slot.relaxed_store_handle(new_handle);
                if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
                    Self::log_updated_code_pointer_table_entry(this, host, slot, old_handle, new_handle);
                }
            }
        } else if HeapLayout::in_read_only_space(old_obj) {
            let new_handle = ExposedTrustedObject::self_trusted_pointer_handle(
                trusted_cast::<TaggedHeapObject, Tagged<ExposedTrustedObject>, ExposedTrustedObject, HeapObject>(
                    old_obj,
                )
                .arrow(),
            );
            slot.relaxed_store_handle(new_handle);
            if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
                Self::log_updated_code_pointer_table_entry(this, host, slot, old_handle, new_handle);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn promote_trusted_pointer_entry_for(this: *mut Self, obj: Tagged<ExposedTrustedObject>) {
        // If we reach here, `obj` is a moved ExposedTrustedObject located in RO
        // space.
        {
            rt::check!(HeapLayout::in_read_only_space(obj.base), v8_fatal, c"HeapLayout::InReadOnlySpace(obj)");
        }
        let instance_type = Map::instance_type(HeapObject::map(obj.arrow() as *const HeapObject).arrow());
        let shared = SharedFlag::new(HeapLayout::in_any_shared_space(obj.base));
        let tag = trusted_pointer_tag_from_instance_type(instance_type, shared);
        let slot = HeapObject::raw_trusted_pointer_field(
            obj.arrow() as *const HeapObject,
            offset_of!(ExposedTrustedObject, self_trusted_pointer) as i32,
            CppHeapPointerTagRange::new(tag),
        );
        let mut old_handle = slot.relaxed_load_handle();
        if old_handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let tpt = IsolateForSandbox::get_trusted_pointer_table_for(
            &mut IsolateForSandbox::new::<Isolate>((*this).isolate),
            CppHeapPointerTagRange::new(tag),
        );
        // To preserve the 1:1 relation between slots and table entries,
        // allocate a new entry (in the trusted_pointer_space of the RO heap) now.
        // The slot will be updated later, when the object is visited.
        let space = IsolateForSandbox::get_trusted_pointer_table_space_for(
            &mut IsolateForSandbox::new::<Isolate>((*this).isolate),
            CppHeapPointerTagRange::new(tag),
            slot.base.address(),
        );
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate((*this).isolate));
        rt::object!(scope = TrustedPointerPublishingScope::construct((*this).isolate, no_js));
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(&raw mut (*tpt).base.base.base));
        let mut new_handle =
            TrustedPointerTable::allocate_and_initialize_entry(tpt, space, obj.base.base.ptr(), tag, scope);
        TrustedPointerPublishingScope::mark_success(scope);
        UnorderedMapU32U32::emplace::<*mut u32, *mut u32, *mut u32, *mut u32, u32, u32>(
            &raw mut (*this).code_pointer_moves,
            &raw mut old_handle,
            &raw mut new_handle,
        );
        UnorderedMapU32Usize::emplace::<*mut usize, *mut u32, usize, *mut u32, usize, u32>(
            &raw mut (*this).promoted_code_to_handle,
            &mut obj.base.address(),
            &raw mut new_handle,
        );
        if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
            if is_2::<ExposedTrustedObject, TaggedHeapObject, Code, CastTraitsCode, ()>(obj) {
                ReadOnlyPromotionImpl::log_promoted_code_pointer_table_entry(
                    trusted_cast::<Tagged<ExposedTrustedObject>, Tagged<Code>, Code, ExposedTrustedObject>(obj),
                    old_handle,
                    new_handle,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn log_updated_pointer(
        this: *mut Self,
        root: Root,
        slot: FullObjectSlot,
        old_slot_value: TaggedHeapObject,
        new_slot_value: TaggedHeapObject,
    ) {
        print_str(
            ostream::shl_void(
                print_str(
                    ostream::shl_void(
                        print_str(
                            ostream::shl_void(
                                print_str(
                                    ostream::shl_i32(
                                        print_str(cout.p(), c"ro-promotion: updated pointer {root ".as_ptr()),
                                        root as i32,
                                    ),
                                    c" slot ".as_ptr(),
                                ),
                                slot.base.address() as *mut rt::c_void,
                            ),
                            c" from ".as_ptr(),
                        ),
                        old_slot_value.base.ptr() as *mut rt::c_void,
                    ),
                    c" to ".as_ptr(),
                ),
                new_slot_value.base.ptr() as *mut rt::c_void,
            ),
            c"}\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_pointer_heap_object(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: CompressedMaybeObjectSlot,
        old_slot_value: TaggedHeapObject,
        new_slot_value: TaggedHeapObject,
    ) {
        print_str(
            ostream::shl_void(
                print_str(
                    ostream::shl_void(
                        print_str(
                            ostream::shl_void(
                                print_str(
                                    ostream::shl_void(
                                        print_str(cout.p(), c"ro-promotion: updated pointer {host ".as_ptr()),
                                        host.address() as *mut rt::c_void,
                                    ),
                                    c" slot ".as_ptr(),
                                ),
                                slot.base.address() as *mut rt::c_void,
                            ),
                            c" from ".as_ptr(),
                        ),
                        old_slot_value.base.ptr() as *mut rt::c_void,
                    ),
                    c" to ".as_ptr(),
                ),
                new_slot_value.base.ptr() as *mut rt::c_void,
            ),
            c"}\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_external_pointer_table_entry(
        this: *mut Self,
        host: TaggedHeapObject,
        slot: ExternalPointerSlot,
        slot_value: usize,
    ) {
        print_str(
            ostream::shl_void(
                print_str(
                    ostream::shl_void(
                        print_str(
                            ostream::shl_void(
                                print_str(cout.p(), c"ro-promotion: updated external pointer slot {host ".as_ptr()),
                                host.address() as *mut rt::c_void,
                            ),
                            c" slot ".as_ptr(),
                        ),
                        slot.base.address() as *mut rt::c_void,
                    ),
                    c" slot_value ".as_ptr(),
                ),
                slot_value as *mut rt::c_void,
            ),
            c"}\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_updated_code_pointer_table_entry(
        this: *mut Self,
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
                            ostream::shl_void(
                                print_str(
                                    ostream::shl_void(
                                        print_str(
                                            cout.p(),
                                            c"ro-promotion: updated code pointer table entry {host ".as_ptr(),
                                        ),
                                        host.address() as *mut rt::c_void,
                                    ),
                                    c" slot ".as_ptr(),
                                ),
                                slot.base.address() as *mut rt::c_void,
                            ),
                            c" from ".as_ptr(),
                        ),
                        &AsHex::new(old_handle as usize, 8, true),
                    ),
                    c" to ".as_ptr(),
                ),
                &AsHex::new(new_handle as usize, 8, true),
            ),
            c"}\n".as_ptr(),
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
    unsafe fn destroy(this: *mut UpdatePointersVisitor) { UpdatePointersVisitor::destroy(this) }
}

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn copy_to_read_only_heap(
        isolate: *mut Isolate,
        promotees: *const vector<TaggedHeapObject, allocator<TaggedHeapObject>>,
        moves: *mut unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    ) {
        let rospace = Heap::read_only_space(Isolate::heap_mut(isolate));
        for mut src in rt::values(
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::begin(promotees).__i,
            vector::<TaggedHeapObject, allocator<TaggedHeapObject>>::end(promotees).__i,
        ) {
            let size = HeapObject::safe_size(src.arrow());
            let mut dst = ReadOnlySpace::allocate_raw(
                rospace,
                *SafeHeapObjectSize::value(&raw const size) as i32,
                AllocationAlignment::TaggedAligned,
            )
            .to_object_checked();
            Heap::copy_block(dst.address(), src.address(), size);
            unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::emplace::<
                *mut TaggedHeapObject,
                *mut TaggedHeapObject,
                *mut TaggedHeapObject,
                *mut TaggedHeapObject,
                TaggedHeapObject,
                TaggedHeapObject,
            >(moves, &raw mut src, &raw mut dst);
            if V8_FLAGS.trace_read_only_promotion_verbose.to_bool() {
                Self::log_promoted_object(src, dst);
            }
        }
    }

    #[inline]
    pub unsafe fn update_pointers(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        moves: *const unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    ) {
        let heap = Isolate::heap_mut(isolate);
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::external_pointer_table(isolate)).base.base.base.base,
        ));
        rt::object!(v = UpdatePointersVisitor::construct(isolate, moves));
        // Iterate all roots.
        rt::object!(
            stack_scope = EmbedderStackStateScope::construct(
                Isolate::heap_mut(isolate),
                EmbedderStackStateOrigin::ExplicitInvocation,
                EmbedderStackState::NoHeapPointers
            )
        );
        Heap::iterate_roots(
            heap,
            rt::base_after::<ObjectVisitor, _, _>(v),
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
        let mut o = HeapObjectIterator::next(it);
        while !o.is_null() {
            visit_object(isolate, o, v as *mut ObjectVisitor);
            o = HeapObjectIterator::next(it);
        }
        // Iterate all objects we just copied into RO space.
        let mut begin = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::begin(moves);
        let end = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end(moves);
        while !eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(begin, end) {
            let dst = (*begin.deref()).second;
            visit_object(isolate, dst, v as *mut ObjectVisitor);
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeHeapObject>>::inc(&raw mut begin);
        }
        UpdatePointersVisitor::zap_old_code_pointer_table_entries(v);
        // Iterate all entries in the JSDispatchTable as they could contain
        // pointers to promoted Code objects.
        let jdt = Isolate::js_dispatch_table(isolate);
        JSDispatchTable::iterate_active_entries_in(
            jdt,
            Heap::js_dispatch_table_space(heap),
            move |handle: JSDispatchHandle| {
                let old_code = JSDispatchTable::get_code(jdt, handle);
                let it = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::find(
                    moves,
                    &raw const old_code.base,
                );
                if eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(
                    it,
                    unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end(moves),
                ) {
                    return;
                }
                let new_code = (*it.arrow()).second;
                check!(is_code_heap_object(new_code), c"IsCode(new_code)");
                // TODO(saelo): is it worth logging something in this case?
                JSDispatchTable::set_code_no_write_barrier(
                    jdt,
                    handle,
                    trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(new_code),
                    isolate,
                );
            },
        );
        // Note the we should technically also update the entries in the
        // read_only_js_dispatch_table_space but it's currently not needed as we
        // won't be accessing them.
    }

    #[inline]
    pub unsafe fn delete_dead_objects(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        moves: *const unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>,
    ) {
        // After moving a source object to a new destination, overwrite the source
        // memory with a filler. This is needed for moved objects that are verified
        // by the heap verifier to have a 1-1 relation with some other object (e.g.
        // objects related to trusted space). The verifier won't compute liveness
        // and instead just iterates linearly over pages. Without this change the
        // verifier would fail on this now-dead object.
        let mut begin = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::begin(moves);
        let end = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::end(moves);
        while !eq_hash_const_iterator::<TaggedHeapObject, TaggedHeapObject>(begin, end) {
            let src = (*begin.deref()).first;
            check!(!HeapLayout::in_read_only_space(src), c"!HeapLayout::InReadOnlySpace(src)");
            Heap::create_filler_object_at(
                Isolate::heap_mut(isolate),
                src.address(),
                HeapObject::size(src.arrow()),
                ClearFreedMemoryMode::new(false),
                optional::<AllocationType>::new_allocation_type(),
            );
            __hash_map_const_iterator::<__hash_const_iterator<*mut HashNodeHeapObject>>::inc(&raw mut begin);
        }
    }
}

impl UpdatePointersVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapU32Usize::destroy(&raw mut (*this).promoted_code_to_handle);
        UnorderedMapU32U32::destroy(&raw mut (*this).code_pointer_moves);
        UnorderedSetKeyEqualSafe::destroy(&raw mut (*this).promoted_objects);
        RootVisitor::destroy(rt::base_after::<ObjectVisitor, _, _>(this));
        ObjectVisitor::destroy(this as *mut ObjectVisitor);
    }
}

pub static UPDATE_POINTERS_VISITOR_VTABLE: rt::Const<(
    rt::VTable<UpdatePointersVisitorVtable>,
    rt::VTable<RootVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UpdatePointersVisitorVtable {
            destroy: UpdatePointersVisitor::destroy,
            delete: |p0| unsafe {
                UpdatePointersVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_pointers: |p0, p1, p2, p3| unsafe {
                UpdatePointersVisitor::visit_pointers_compressed_object_slot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointers_2: |p0, p1, p2, p3| unsafe {
                UpdatePointersVisitor::visit_pointers(p0, rt::same_bytes(p1), rt::same_bytes(p2), rt::same_bytes(p3))
            },
            visit_instruction_stream_pointer: |p0, p1, p2| unsafe {
                UpdatePointersVisitor::visit_instruction_stream_pointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_custom_weak_pointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::visit_custom_weak_pointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            visit_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_pointer_compressed_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_custom_weak_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_custom_weak_pointer(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_ephemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::visit_ephemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_code_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_code_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_embedded_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_embedded_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_external_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_internal_reference: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_internal_reference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_off_heap_target: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_off_heap_target(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            visit_external_pointer: |p0, p1, p2| unsafe {
                UpdatePointersVisitor::visit_external_pointer(p0, rt::same_bytes(p1), p2)
            },
            visit_cpp_heap_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_cpp_heap_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_trusted_pointer: |p0, p1, p2, p3| unsafe {
                UpdatePointersVisitor::visit_trusted_pointer(
                    p0,
                    rt::same_bytes(p1),
                    p2,
                    TrustedPointerMode::from_raw(p3),
                )
            },
            visit_protected_pointer: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            visit_protected_pointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_protected_pointer_protected_maybe_object_slot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_trusted_pointer_table_entry: |p0, p1, p2| unsafe {
                UpdatePointersVisitor::visit_trusted_pointer_table_entry(p0, rt::same_bytes(p1), p2)
            },
            visit_js_dispatch_table_entry: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_js_dispatch_table_entry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::visit_js_dispatch_table_entry_instruction_stream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            visit_map_pointer: |p0, p1| unsafe { UpdatePointersVisitor::visit_map_pointer(p0, rt::same_bytes(p1)) },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                UpdatePointersVisitor::visit_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                UpdatePointersVisitor::visit_compressed_root_pointers(
                    p0,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UpdatePointersVisitor, base_root_visitor) as isize),
        type_info: std::ptr::null(),
        slots: RootVisitorVtable {
            destroy: |p0| unsafe {
                UpdatePointersVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                        as *mut UpdatePointersVisitor,
                )
            },
            delete: |p0| unsafe {
                UpdatePointersVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                        as *mut UpdatePointersVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(UpdatePointersVisitor, base_root_visitor)) as *mut rt::c_void
                );
            },
            visit_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                UpdatePointersVisitor::visit_root_pointers(
                    (p0 as *mut u8).sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                        as *mut UpdatePointersVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_root_pointer: |p0, p1, p2, p3| unsafe {
                RootVisitor::visit_root_pointer(p0, Root::from_raw(p1), p2, rt::same_bytes(p3))
            },
            visit_compressed_root_pointers: |p0, p1, p2, p3, p4| unsafe {
                UpdatePointersVisitor::visit_compressed_root_pointers(
                    (p0 as *mut u8).sub(offset_of!(UpdatePointersVisitor, base_root_visitor))
                        as *mut UpdatePointersVisitor,
                    Root::from_raw(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            visit_running_code: |p0, p1, p2| unsafe {
                RootVisitor::visit_running_code(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            synchronize: |p0, p1| unsafe { RootVisitor::synchronize(p0, SyncTag::from_raw(p1)) },
            collector: |p0| unsafe { RootVisitor::collector(p0) as i32 },
        },
    },
));

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn log_promoted_object(src: TaggedHeapObject, dst: TaggedHeapObject) {
        print_str(
            ostream::shl_void(
                print_str(
                    ostream::shl_void(
                        print_str(cout.p(), c"ro-promotion: promoted object {from ".as_ptr()),
                        src.base.ptr() as *mut rt::c_void,
                    ),
                    c" to ".as_ptr(),
                ),
                dst.base.ptr() as *mut rt::c_void,
            ),
            c"}\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn log_promoted_code_pointer_table_entry(code: Tagged<Code>, old_handle: u32, new_handle: u32) {
        print_str(
            print_as_hex(
                print_str(
                    print_as_hex(
                        print_str(
                            ostream::shl_void(
                                print_str(cout.p(), c"ro-promotion: promoted code pointer table entry {code ".as_ptr()),
                                code.base.base.ptr() as *mut rt::c_void,
                            ),
                            c" slot ".as_ptr(),
                        ),
                        &AsHex::new(old_handle as usize, 8, true),
                    ),
                    c" to ".as_ptr(),
                ),
                &AsHex::new(new_handle as usize, 8, true),
            ),
            c"}\n".as_ptr(),
        );
    }
}

impl ReadOnlyPromotion {
    pub unsafe fn promote(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        no_gc: *const DisallowGarbageCollection,
    ) {
        // Visit the mutable heap and determine the set of objects that can be
        // promoted to RO space.
        let mut promotees = rt::room!(vector<TaggedHeapObject, allocator<TaggedHeapObject>>);
        Committee::determine_promotees_isolate(&raw mut promotees, isolate, *no_gc, safepoint_scope);
        let _promotees = rt::guard(&raw mut promotees);
        // Physically copy promotee objects to RO space and track all object moves.
        rt::scoped!(unordered_map<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>, moves = unordered_map::<TaggedHeapObject, TaggedHeapObject, ObjectHasher, KeyEqualSafe>::new());
        ReadOnlyPromotionImpl::copy_to_read_only_heap(isolate, &raw const promotees, &raw mut moves);
        // Update all references to moved objects to point at their new location in
        // RO space.
        ReadOnlyPromotionImpl::update_pointers(isolate, safepoint_scope, &raw const moves);
        ReadOnlyPromotionImpl::delete_dead_objects(isolate, safepoint_scope, &raw const moves);
    }
}
