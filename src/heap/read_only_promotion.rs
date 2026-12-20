// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-promotion.cc, src/heap/read-only-promotion.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::{ExternalPointerTag, TagRange, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__hash_table::{
    __Cr_op_eq_T_T_6fbb5, __Cr_op_ne_T_T_abc4b, __hash_const_iterator, __hash_const_iterator_d0c6, __hash_iterator,
    __hash_node_0ddd, __hash_node_6bfd,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_610_04e97, __Cr_get_T_610_76855};
use crate::lib::__vector::vector::vector_Tagged_HeapObject;
use crate::lib::unordered_map::{
    __Cr_op_eq_T_T_7a4cb, __Cr_op_eq_T_T_95895, __hash_map_const_iterator, __hash_map_iterator, unordered_map_b4e5,
    unordered_map_u32_u32, unordered_map_usize_CallReaction,
};
use crate::lib::unordered_set::unordered_set_21b2;
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag, JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal, base_CmpNEImpl_T_T_425_301d5};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{DisallowJavascriptExecution, internal_PerThreadAssertScopeEmpty_a2f5d};
use crate::src::common::globals::{PtrComprCageBase, TrustedPointerMode, kAcquireLoad, kTaggedAligned};
use crate::src::common::ptr_compr::{ExternalCodeCompressionScheme, MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::{
    EmbedderStackStateScope, Heap, HeapObjectIterator, embedder_stack_state_origin, heap_iterate_roots_mode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::SafepointScope;
use crate::src::heap::visit_object::VisitObject;
use crate::src::objects::api_callbacks::{AccessCheckInfo, AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_HeapObject_Object_Tagged, TrustedCast_Tagged_HeapObject, TryCast_TemplateInfo_HeapObject_Tagged,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Is_T_202_6239f,
    internal_TrustedCast_T_SourceLocation_390_8b37f,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot, OffHeapCompressedObjectSlot};
use crate::src::objects::fixed_array::ArrayList;
use crate::src::objects::heap_object::{HeapObject, IsCode_Tagged_HeapObject, IsExposedTrustedObject};
use crate::src::objects::instance_type::{
    IsAccessCheckInfo_InstanceType, IsAccessorInfo_InstanceType, IsArrayList_InstanceType, IsCodeWrapper_InstanceType,
    IsCode_InstanceType, IsFunctionTemplateInfo_InstanceType, IsFunctionTemplateRareData_InstanceType,
    IsInterceptorInfo_InstanceType, IsJSExternalObject_InstanceType, IsObjectTemplateInfo_InstanceType,
    IsScopeInfo_InstanceType, IsSharedFunctionInfo_InstanceType, IsSymbol_InstanceType,
};
use crate::src::objects::js_objects::JSExternalObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::op_shl_InstanceType;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullObjectSlot, SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8,
    SlotBase_OffHeapObjectSlot_u32_4, TrustedPointerSlot, internal_kSlotDataSize_4d82c, internal_kSlotDataSize_e5c4a,
};
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49,
};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::templates::{FunctionTemplateInfo, FunctionTemplateRareData, ObjectTemplateInfo, TemplateInfo};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, RootVisitor_vtable};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::segmented_table::SegmentedTableBase_UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTagFromInstanceType, kCodeTrustedPointerTag};
use crate::src::utils::ostreams::{AsHex, op_shl};
use rt::offset_of;

pub unsafe fn Contains_unordered_set_21b2_ref(s: *const unordered_set_21b2, o: Tagged_HeapObject) -> bool {
    unordered_set_21b2::count_Tagged_HeapObject_ref(s, &raw const o) != 0
}

pub unsafe fn Contains(s: *const unordered_map_b4e5, o: Tagged_HeapObject) -> bool {
    unordered_map_b4e5::count_Tagged_HeapObject_ref(s, &raw const o) != 0
}

pub type PromoRecommendation = i32;
pub mod promo_recommendation {
    /// Do not promote this object.
    pub const kReject: i32 = 0;
    /// Do promote this object.
    pub const kPromote: i32 = 1;
    /// Promote if it's referenced by an object that must be promoted, otherwise
    /// do not promote.
    /// This is a rare case when by looking at an object itself it's not clear
    /// whether it should be promoted or not. The decision can be made later
    /// only taking into account where it's used.
    /// One of such examples is ArrayList which shouldn't be promoted unless
    /// it's a value of TemplateInfoWithProperties::property_list or
    /// TemplateInfoWithProperties::property_accessors of a template that
    /// should be promoted to RO space.
    pub const kMatchHost: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Committee {
    pub isolate_: *mut Isolate,
    pub ref_encoder_: ExternalReferenceEncoder,
    pub promo_accepted_: unordered_set_21b2,
    pub promo_rejected_: unordered_set_21b2,
    pub promo_deferred_: unordered_set_21b2,
}

impl rt::Destroy for Committee {
    #[inline(always)]
    unsafe fn destroy(this: *mut Committee) { Committee::dtor(this) }
}

impl Committee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_21b2::__Cr_dtor_eee2f(&raw mut (*this).promo_deferred_);
        unordered_set_21b2::__Cr_dtor_eee2f(&raw mut (*this).promo_rejected_);
        unordered_set_21b2::__Cr_dtor_eee2f(&raw mut (*this).promo_accepted_);
    }

    #[inline]
    pub unsafe fn DeterminePromotees_Isolate_ptr(
        ret: *mut vector_Tagged_HeapObject,
        isolate: *mut Isolate,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
        safepoint_scope: *const SafepointScope,
    ) {
        {
            rt::temp!(t_1, Self);
            Self::ctor(t_1.p(), isolate);
            Self::DeterminePromotees(ret, t_1.live(), safepoint_scope);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        ExternalReferenceEncoder::ctor(&raw mut (*this).ref_encoder_, isolate);
        (*this).promo_accepted_ = unordered_set_21b2::new();
        (*this).promo_rejected_ = unordered_set_21b2::new();
        (*this).promo_deferred_ = unordered_set_21b2::new();
    }

    #[inline]
    pub unsafe fn DeterminePromotees(
        ret: *mut vector_Tagged_HeapObject,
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
        let mut promo_accepted_list = vector_Tagged_HeapObject::new();
        let _promo_accepted_list = rt::guard(&raw mut promo_accepted_list);
        // We assume that a full and precise GC has reclaimed all dead objects
        // and therefore that no filtering of unreachable objects is required here.
        rt::local!(it, HeapObjectIterator);
        HeapObjectIterator::ctor_SafepointScope_ref(
            it,
            Isolate::heap((*this).isolate_),
            safepoint_scope,
            HeapObjectIterator::kNoFiltering,
        );
        let _it = rt::guard(it);
        let mut o = HeapObjectIterator::Next(it);
        while !o.is_null() {
            'next: {
                // Note that cycles prevent us from promoting/rejecting each subgraph as
                // we visit it, since locally we cannot determine whether the deferred
                // decision on the 'cycle object' will be 'promote' or 'reject'. This
                // could be solved if necessary (with more complex code), but for now
                // there are no performance issues.
                let mut accepted_subgraph = unordered_set_21b2::new(); // Either all are accepted or none.
                let _accepted_subgraph = rt::guard(&raw mut accepted_subgraph);
                let mut accepted_subgraph_list = vector_Tagged_HeapObject::new();
                let _accepted_subgraph_list = rt::guard(&raw mut accepted_subgraph_list);
                let mut visited = unordered_set_21b2::new(); // Cycle detection.
                let _visited = rt::guard(&raw mut visited);
                if !Self::EvaluateSubgraph(
                    this,
                    __Cr_optional_15d95::<Tagged_HeapObject>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    o,
                    &raw mut accepted_subgraph,
                    &raw mut visited,
                    &raw mut accepted_subgraph_list,
                ) {
                    break 'next;
                }
                if unordered_set_21b2::empty(&raw const accepted_subgraph) {
                    break 'next;
                }
                if (*v8_flags.p()).trace_read_only_promotion.to_bool() {
                    Self::LogAcceptedPromotionSet(&raw const accepted_subgraph);
                }
                unordered_set_21b2::insert_7f04(
                    &raw mut (*this).promo_accepted_,
                    unordered_set_21b2::__Cr_begin_aca29(&raw mut accepted_subgraph),
                    unordered_set_21b2::__Cr_end_58833(&raw mut accepted_subgraph),
                );
                vector_Tagged_HeapObject::__Cr_insert_T_T_T_542_c4e87(
                    &raw mut promo_accepted_list,
                    __wrap_iter::<*const Tagged_HeapObject>::new_T_56(vector_Tagged_HeapObject::end(
                        &raw mut promo_accepted_list,
                    )),
                    vector_Tagged_HeapObject::begin(&raw mut accepted_subgraph_list),
                    vector_Tagged_HeapObject::end(&raw mut accepted_subgraph_list),
                );
            }
            o = HeapObjectIterator::Next(it);
        }
        if (*v8_flags.p()).trace_read_only_promotion.to_bool() {
            let mut begin_1 = unordered_set_21b2::__Cr_begin_aca29(&raw mut (*this).promo_deferred_);
            let end_1 = unordered_set_21b2::__Cr_end_58833(&raw mut (*this).promo_deferred_);
            while __Cr_op_ne_T_T_abc4b::<Tagged_HeapObject, Tagged_HeapObject>(begin_1, end_1) {
                let mut o = *begin_1.op_deref();
                Self::LogRejectedPromotionForNoMatchingHost(this, o);
                __hash_const_iterator_d0c6::op_inc(&raw mut begin_1);
            }
        }
        // Remove duplicates from the promo_accepted_list. Note we have to jump
        // through these hoops in order to preserve deterministic ordering
        // (otherwise simply using the promo_accepted_ set would be sufficient).
        let mut seen_promotees = unordered_set_21b2::new();
        let _seen_promotees = rt::guard(&raw mut seen_promotees);
        *ret = vector_Tagged_HeapObject::new();
        let _promotees = rt::guard(ret);
        vector_Tagged_HeapObject::__Cr_reserve_usize_4df19(
            ret,
            vector_Tagged_HeapObject::size(&raw const promo_accepted_list),
        );
        for o in rt::values(
            vector_Tagged_HeapObject::begin(&raw mut promo_accepted_list).__i_,
            vector_Tagged_HeapObject::end(&raw mut promo_accepted_list).__i_,
        ) {
            if Contains_unordered_set_21b2_ref(&raw const seen_promotees, o) {
                continue;
            }
            unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(&raw mut seen_promotees, &raw const o);
            vector_Tagged_HeapObject::__Cr_push_back_T_7444b(ret, o);
        }
        let _cmp = CmpEQImpl_usize_usize(
            vector_Tagged_HeapObject::size(ret),
            unordered_set_21b2::__Cr_size_const_25261(&raw const (*this).promo_accepted_),
        );
        rt::check!(_cmp, V8_Fatal, c"promotees.size() == promo_accepted_.size()");
        core::mem::forget(_promotees);
    }

    /// Returns `false` if the subgraph rooted at `o` is rejected.
    /// Returns `true` if it is accepted, or if we've reached a cycle and `o`
    /// will be processed further up the callchain.
    #[inline]
    pub unsafe fn EvaluateSubgraph(
        this: *mut Self,
        maybe_host: __Cr_optional_15d95<Tagged_HeapObject>,
        o: Tagged_HeapObject,
        accepted_subgraph: *mut unordered_set_21b2,
        visited: *mut unordered_set_21b2,
        promotees: *mut vector_Tagged_HeapObject,
    ) -> bool {
        if HeapLayout::InReadOnlySpace(o) {
            return true;
        }
        if Contains_unordered_set_21b2_ref(&raw const (*this).promo_rejected_, o) {
            return false;
        }
        if Contains_unordered_set_21b2_ref(&raw const (*this).promo_accepted_, o) {
            return true;
        }
        if Contains_unordered_set_21b2_ref(visited, o) {
            return true;
        }
        unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(visited, &raw const o);
        let recommendation = Self::GetPromoRecommendation(this, (*this).isolate_, o);
        match recommendation {
            promo_recommendation::kPromote => {}
            promo_recommendation::kReject => {
                let parts = unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(
                    &raw mut (*this).promo_rejected_,
                    &raw const o,
                );
                let inserted = __Cr_get_T_604_94f2d::<__hash_const_iterator_d0c6, bool>(&raw const parts);
                if (*v8_flags.p()).trace_read_only_promotion.to_bool() && *inserted {
                    Self::LogRejectedPromotionForFailedPredicate(o);
                }
                return false;
            }
            promo_recommendation::kMatchHost => {
                if !maybe_host.base.base.base.base.base.__Cr_has_value_const_bef97() {
                    // We've met this object during regular heap iteration and don't know
                    // yet how it's used. Postpone the decision for later.
                    unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(
                        &raw mut (*this).promo_deferred_,
                        &raw const o,
                    );
                    unordered_set_21b2::erase_Tagged_HeapObject_ref(visited, &raw const o);
                    return false;
                }
                // This object is referenced by another promotion candidate, so
                // let this one be promoted too.
                unordered_set_21b2::erase_Tagged_HeapObject_ref(&raw mut (*this).promo_deferred_, &raw const o);
            }
            _ => {}
        }
        // Recurse into outgoing pointers.
        let mut v = Committee_CandidateVisitor::new(this, accepted_subgraph, visited, promotees, maybe_host);
        VisitObject((*this).isolate_, o, &raw mut v as *mut ObjectVisitor);
        if !Committee_CandidateVisitor::all_slots_are_promo_candidates(&raw const v) {
            let parts_2 = unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(
                &raw mut (*this).promo_rejected_,
                &raw const o,
            );
            let inserted = __Cr_get_T_604_94f2d::<__hash_const_iterator_d0c6, bool>(&raw const parts_2);
            if (*v8_flags.p()).trace_read_only_promotion.to_bool() && *inserted {
                Self::LogRejectedPromotionForInvalidSubgraph(
                    this,
                    o,
                    Committee_CandidateVisitor::first_rejected_slot_offset(&raw const v),
                );
            }
            let mut info = internal_Tagged_c3d49::<TemplateInfo, Tagged_HeapObject>::new();
            if TryCast_TemplateInfo_HeapObject_Tagged(o, &raw mut info) {
                rt::check!(!TemplateInfo::should_promote_to_read_only(info.op_arrow()), V8_Fatal, c"v8::Template was asked to be promoted to read only space but it wasn't possible. Use --trace-read-only-promotion for debugging.");
            }
            return false;
        }
        unordered_set_21b2::__Cr_insert_Tagged_HeapObject_ref_ae648(accepted_subgraph, &raw const o);
        vector_Tagged_HeapObject::__Cr_push_back_T_7444b(promotees, o);
        // Some sanity checks for general-purpose objects (they should be included
        // only as a part of expected hosts).
        true
    }

    // TODO(jgruber): Don't forget to extend ReadOnlyPromotionImpl::Verify when
    // adding new object types here.

    #[inline]
    pub unsafe fn GetPromoRecommendation(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_HeapObject,
    ) -> PromoRecommendation {
        let itype = Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow());
        // if { ... } else
        if IsAccessCheckInfo_InstanceType(itype) {
            Self::GetPromoRecommendationAccessCheckInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessCheckInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsAccessorInfo_InstanceType(itype) {
            Self::GetPromoRecommendationAccessorInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<AccessorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsArrayList_InstanceType(itype) {
            Self::GetPromoRecommendationArrayList(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ArrayList>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsCode_InstanceType(itype) {
            Self::GetPromoRecommendationCode(
                committee,
                isolate,
                TrustedCast_Tagged_HeapObject::<Code>(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsCodeWrapper_InstanceType(itype) {
            Self::GetPromoRecommendationCodeWrapper(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<CodeWrapper>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsJSExternalObject_InstanceType(itype) {
            Self::GetPromoRecommendationJSExternalObject(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<JSExternalObject>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsObjectTemplateInfo_InstanceType(itype) {
            Self::GetPromoRecommendationObjectTemplateInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ObjectTemplateInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsFunctionTemplateInfo_InstanceType(itype) {
            Self::GetPromoRecommendationFunctionTemplateInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsFunctionTemplateRareData_InstanceType(itype) {
            Self::GetPromoRecommendationFunctionTemplateRareData(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateRareData>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsInterceptorInfo_InstanceType(itype) {
            Self::GetPromoRecommendationInterceptorInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<InterceptorInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsScopeInfo_InstanceType(itype) {
            Self::GetPromoRecommendationScopeInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ScopeInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsSharedFunctionInfo_InstanceType(itype) {
            Self::GetPromoRecommendationSharedFunctionInfo(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SharedFunctionInfo>(
                    o,
                    SourceLocation::CurrentIfDebug(),
                ),
            )
        } else if IsSymbol_InstanceType(itype) {
            Self::GetPromoRecommendationSymbol(
                committee,
                isolate,
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Symbol>(o, SourceLocation::CurrentIfDebug()),
            )
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationAccessCheckInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<AccessCheckInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationAccessorInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<AccessorInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationArrayList(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<ArrayList, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kMatchHost
    }

    /// Promote v8::External only if it's used by a v8::Template that was
    /// explicitly requested to be promoted to RO space.
    #[inline]
    pub unsafe fn GetPromoRecommendationJSExternalObject(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<JSExternalObject, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        // Promote v8::External only if it's used by a v8::Template that was
        // explicitly requested to be promoted to RO space.
        promo_recommendation::kMatchHost
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationFunctionTemplateInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<FunctionTemplateInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::FunctionTemplate::SealAndPrepareForPromotionToReadOnly(..).
        if TemplateInfo::should_promote_to_read_only(o.op_arrow() as *const TemplateInfo) {
            promo_recommendation::kPromote
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationFunctionTemplateRareData(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<FunctionTemplateRareData, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationCode(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        if Builtins::kCodeObjectsAreInROSpace && Code::is_builtin(o.op_arrow()) {
            promo_recommendation::kPromote
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationCodeWrapper(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<CodeWrapper, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        Self::GetPromoRecommendationCode(
            committee,
            isolate,
            CodeWrapper::code(o.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        )
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationInterceptorInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<InterceptorInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationObjectTemplateInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<ObjectTemplateInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::ObjectTemplate::SealAndPrepareForPromotionToReadOnly(..).
        if TemplateInfo::should_promote_to_read_only(o.op_arrow() as *const TemplateInfo) {
            promo_recommendation::kPromote
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationScopeInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<ScopeInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationSharedFunctionInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<SharedFunctionInfo, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        // Only internal SFIs are guaranteed to remain immutable.
        if SharedFunctionInfo::has_script(o.op_arrow(), kAcquireLoad) {
            return promo_recommendation::kReject;
        }
        // kIllegal is used for js_global_object_function, which is created during
        // bootstrapping but never rooted. We currently assumed that all objects in
        // the snapshot are live. But RO space is 1) not GC'd and 2) serialized
        // verbatim, preserving dead objects. As a workaround, exclude this builtin
        // id from RO allocation.
        // TODO(jgruber): A better solution. Remove the liveness assumption (see
        // test-heap-profiler.cc)? Overwrite dead RO objects with fillers
        // pre-serialization? Implement a RO GC pass pre-serialization?
        if SharedFunctionInfo::HasBuiltinId(o.op_arrow())
            && SharedFunctionInfo::builtin_id(o.op_arrow()) != builtin::Illegal
        {
            // Any uncompiled builtin SFI must have a script and have been rejected
            // above.
            let _cmp = base_CmpNEImpl_T_T_425_301d5(SharedFunctionInfo::builtin_id(o.op_arrow()), builtin::CompileLazy);
            rt::check!(_cmp, V8_Fatal, c"o->builtin_id() != Builtin::kCompileLazy");
            return promo_recommendation::kPromote;
        }
        // Api functions are good candidates for promotion.
        if SharedFunctionInfo::IsApiFunction(o.op_arrow()) {
            return promo_recommendation::kPromote;
        }
        promo_recommendation::kReject
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationSymbol(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: internal_Tagged_c3d49<Symbol, Tagged_HeapObject>,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }
}

/// Recurses into all tagged slots of an object and tracks whether predicates
/// failed on any part of the subgraph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Committee_CandidateVisitor {
    pub base: ObjectVisitor,
    pub committee_: *mut Committee,
    pub accepted_subgraph_: *mut unordered_set_21b2,
    pub visited_: *mut unordered_set_21b2,
    pub promotees_: *mut vector_Tagged_HeapObject,
    pub maybe_host_: __Cr_optional_15d95<Tagged_HeapObject>,
    pub first_rejected_slot_offset_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Committee_CandidateVisitor_vtable {
    pub destroy: unsafe fn(*mut Committee_CandidateVisitor),
    pub delete: unsafe fn(*mut Committee_CandidateVisitor),
    pub VisitPointers: unsafe fn(*mut Committee_CandidateVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut Committee_CandidateVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut Committee_CandidateVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut Committee_CandidateVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut Committee_CandidateVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut Committee_CandidateVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut Committee_CandidateVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut Committee_CandidateVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitTrustedPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut Committee_CandidateVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry: unsafe fn(*mut Committee_CandidateVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut Committee_CandidateVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut Committee_CandidateVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut Committee_CandidateVisitor, usize),
}

pub static Committee_CandidateVisitor_VTABLE: rt::Const<(rt::VTable<Committee_CandidateVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Committee_CandidateVisitor_vtable {
            destroy: Committee_CandidateVisitor::dtor,
            delete: |p0| unsafe {
                Committee_CandidateVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                Committee_CandidateVisitor::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                Committee_CandidateVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                Committee_CandidateVisitor::VisitInstructionStreamPointer(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCodeTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitEmbeddedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                Committee_CandidateVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitTrustedPointerTableEntry(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe { Committee_CandidateVisitor::VisitMapPointer(p0, rt::same_bytes(p1)) },
        },
    },));

impl Committee_CandidateVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectVisitor::dtor(this as *mut ObjectVisitor); }

    #[inline]
    pub unsafe fn new(
        committee: *mut Committee,
        accepted_subgraph: *mut unordered_set_21b2,
        visited: *mut unordered_set_21b2,
        promotees: *mut vector_Tagged_HeapObject,
        maybe_host: __Cr_optional_15d95<Tagged_HeapObject>,
    ) -> Self {
        let mut this = Self {
            base: ObjectVisitor::new(),
            committee_: committee,
            accepted_subgraph_: accepted_subgraph,
            visited_: visited,
            promotees_: promotees,
            maybe_host_: maybe_host,
            first_rejected_slot_offset_: -1,
        };
        this.base.vptr = &raw const Committee_CandidateVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn first_rejected_slot_offset(this: *const Self) -> i32 { (*this).first_rejected_slot_offset_ }

    #[inline]
    pub unsafe fn all_slots_are_promo_candidates(this: *const Self) -> bool {
        (*this).first_rejected_slot_offset_ == -1
    }

    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        if !Self::all_slots_are_promo_candidates(this) {
            return;
        }
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            'next: {
                let maybe_object =
                    slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*(*this).committee_).isolate_));
                let mut heap_object = Tagged_HeapObject::new();
                if !maybe_object
                    .base
                    .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut heap_object,
                    )
                {
                    break 'next;
                }
                if !Committee::EvaluateSubgraph(
                    (*this).committee_,
                    __Cr_optional_15d95::<Tagged_HeapObject>::__Cr_new_T_389_124fd(host),
                    heap_object,
                    (*this).accepted_subgraph_,
                    (*this).visited_,
                    (*this).promotees_,
                ) {
                    (*this).first_rejected_slot_offset_ = slot.base.address().wrapping_sub(host.address()) as i32;
                    return;
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_post_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot.base,
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            host,
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        let slot = HeapObject::RawMaybeWeakField(host.op_arrow(), offset_of!(HeapObject, map_) as i32);
        Self::VisitPointers_CompressedMaybeObjectSlot(this, host, slot, slot.base.internal_op_add_u32_const_28566(1));
    }

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        if !Self::all_slots_are_promo_candidates(this) {
            return;
        }
        let handle = slot.Relaxed_LoadHandle();
        if handle == kNullTrustedPointerHandle {
            return;
        }
        let isolate = (*(*this).committee_).isolate_;
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate(isolate),
            slot.tag_range(),
        );
        let obj_addr = TrustedPointerTable::Get(tpt, handle, slot.tag_range());
        let heap_object =
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(obj_addr), SourceLocation::CurrentIfDebug());
        if !Committee::EvaluateSubgraph(
            (*this).committee_,
            __Cr_optional_15d95::<Tagged_HeapObject>::__Cr_new_T_389_124fd(host),
            heap_object,
            (*this).accepted_subgraph_,
            (*this).visited_,
            (*this).promotees_,
        ) {
            (*this).first_rejected_slot_offset_ = slot.base.address().wrapping_sub(host.address()) as i32;
        }
    }
}

impl Committee {
    #[inline]
    pub unsafe fn LogAcceptedPromotionSet(os: *const unordered_set_21b2) {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"ro-promotion: accepted set {".as_ptr());
        let mut begin_1 = unordered_set_21b2::__Cr_begin_const_3158d(os);
        let end_1 = unordered_set_21b2::__Cr_end_const_f7e45(os);
        while __Cr_op_ne_T_T_abc4b::<Tagged_HeapObject, Tagged_HeapObject>(begin_1, end_1) {
            let o = *begin_1.op_deref();
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(cout.p(), o.base.ptr() as *mut rt::c_void),
                c", ".as_ptr(),
            );
            __hash_const_iterator_d0c6::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"}\n".as_ptr());
    }

    #[inline]
    pub unsafe fn LogRejectedPromotionForFailedPredicate(o: Tagged_HeapObject) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstanceType(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_void_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                cout.p(),
                                c"ro-promotion: rejected due to failed predicate ".as_ptr(),
                            ),
                            o.base.ptr() as *mut rt::c_void,
                        ),
                        c" (".as_ptr(),
                    ),
                    Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow()),
                ),
                c")".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn LogRejectedPromotionForNoMatchingHost(this: *mut Self, o: Tagged_HeapObject) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_InstanceType(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_void_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                cout.p(),
                                c"ro-promotion: rejected because it wasn't included into any accepted set ".as_ptr(),
                            ),
                            o.base.ptr() as *mut rt::c_void,
                        ),
                        c" (".as_ptr(),
                    ),
                    Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow()),
                ),
                c")".as_ptr(),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn LogRejectedPromotionForInvalidSubgraph(
        this: *mut Self,
        o: Tagged_HeapObject,
        first_rejected_slot_offset: i32,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_InstanceType(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_void_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        cout.p(),
                                        c"ro-promotion: rejected due to rejected subgraph ".as_ptr(),
                                    ),
                                    o.base.ptr() as *mut rt::c_void,
                                ),
                                c" (".as_ptr(),
                            ),
                            Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow()),
                        ),
                        c")".as_ptr(),
                    ),
                    c" at slot offset ".as_ptr(),
                ),
                first_rejected_slot_offset,
            ),
            c" ".as_ptr(),
        );
        let slot = HeapObject::RawMaybeWeakField(o.op_arrow(), first_rejected_slot_offset);
        let maybe_object = slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        let mut heap_object = Tagged_HeapObject::new();
        if maybe_object
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut heap_object,
            )
        {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_InstanceType(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(cout.p(), heap_object.base.ptr() as *mut rt::c_void),
                            c" (".as_ptr(),
                        ),
                        Map::instance_type(HeapObject::map(heap_object.op_arrow()).op_arrow()),
                    ),
                    c")".as_ptr(),
                ),
                c"\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(cout.p(), c"<cleared weak object>\n".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotionImpl {
    pub _empty: u8,
}

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn CopyToReadOnlyHeap(
        isolate: *mut Isolate,
        promotees: *const vector_Tagged_HeapObject,
        moves: *mut unordered_map_b4e5,
    ) {
        let rospace = Heap::read_only_space(Isolate::heap(isolate));
        for mut src in rt::values(
            vector_Tagged_HeapObject::begin_const(promotees).__i_,
            vector_Tagged_HeapObject::end_const(promotees).__i_,
        ) {
            let size = HeapObject::SafeSize(src.op_arrow());
            let mut dst = ReadOnlySpace::AllocateRaw(
                rospace,
                *StrongAlias::<HeapObjectSizeTag, u32>::value_const(&raw const size) as i32,
                kTaggedAligned,
            )
            .ToObjectChecked();
            Heap::CopyBlock(dst.address(), src.address(), size);
            unordered_map_b4e5::emplace_Tagged_HeapObject_ref_T_1090::<*mut Tagged_HeapObject>(
                moves,
                &raw mut src,
                &raw mut dst,
            );
            if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
                Self::LogPromotedObject(src, dst);
            }
        }
    }

    #[inline]
    pub unsafe fn UpdatePointers(
        mut isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        moves: *const unordered_map_b4e5,
    ) {
        let heap = Isolate::heap(isolate);
        let _unseal_scope = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(
            &raw mut (*Isolate::external_pointer_table(isolate)).base.base.base.base,
        ));
        rt::local!(v, ReadOnlyPromotionImpl_UpdatePointersVisitor);
        ReadOnlyPromotionImpl_UpdatePointersVisitor::ctor(v, isolate, moves);
        let _v = rt::guard(v);
        // Iterate all roots.
        rt::local!(stack_scope, EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            stack_scope,
            Isolate::heap(isolate),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(stack_scope);
        Heap::IterateRoots(
            heap,
            &raw mut (*v).base_RootVisitor,
            EnumSet::<i32, i32>::base_new_a428f(),
            heap_iterate_roots_mode::kMainIsolate,
        );
        // Iterate all objects on the mutable heap.
        // We assume that a full and precise GC has reclaimed all dead objects
        // and therefore that no filtering of unreachable objects is required here.
        rt::local!(it, HeapObjectIterator);
        HeapObjectIterator::ctor_SafepointScope_ref(it, heap, safepoint_scope, HeapObjectIterator::kNoFiltering);
        let _it = rt::guard(it);
        let mut o = HeapObjectIterator::Next(it);
        while !o.is_null() {
            VisitObject(isolate, o, v as *mut ObjectVisitor);
            o = HeapObjectIterator::Next(it);
        }
        // Iterate all objects we just copied into RO space.
        let mut begin_1 = unordered_map_b4e5::begin_const(moves);
        let end_1 = unordered_map_b4e5::end_const(moves);
        while !__Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let dst = __Cr_get_T_610_04e97::<Tagged_HeapObject, Tagged_HeapObject>(&raw mut parts);
            VisitObject(isolate, *dst, v as *mut ObjectVisitor);
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0ddd>>::op_inc(&raw mut begin_1);
        }
        ReadOnlyPromotionImpl_UpdatePointersVisitor::ZapOldCodePointerTableEntries(v);
        // Iterate all entries in the JSDispatchTable as they could contain
        // pointers to promoted Code objects.
        let jdt = Isolate::js_dispatch_table(isolate);
        JSDispatchTable::internal_IterateActiveEntriesIn_Lambda_Space_ptr_Lambda_453_ec271(
            jdt,
            Heap::js_dispatch_table_space(heap),
            ReadOnlyPromotionImpl_UpdatePointers_Lambda { jdt, moves, isolate: &raw mut isolate },
        );
        // Note the we should technically also update the entries in the
        // read_only_js_dispatch_table_space but it's currently not needed as we
        // won't be accessing them.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotionImpl_UpdatePointers_Lambda {
    pub jdt: *mut JSDispatchTable,
    pub moves: *const unordered_map_b4e5,
    pub isolate: *mut *mut Isolate,
}

impl ReadOnlyPromotionImpl_UpdatePointers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, handle: StrongAlias<JSDispatchHandleAliasTag, u32>) {
        let old_code = JSDispatchTable::GetCode((*this).jdt, handle);
        let it = unordered_map_b4e5::find_Tagged_HeapObject_ref_const((*this).moves, &raw const old_code.base);
        if __Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(
            it,
            unordered_map_b4e5::end_const((*this).moves),
        ) {
            return;
        }
        let new_code = (*it.op_arrow()).second;
        rt::check!(IsCode_Tagged_HeapObject(new_code), V8_Fatal, c"IsCode(new_code)");
        // TODO(saelo): is it worth logging something in this case?
        JSDispatchTable::SetCodeNoWriteBarrier(
            (*this).jdt,
            handle,
            TrustedCast_Tagged_HeapObject::<Code>(new_code, SourceLocation::CurrentIfDebug()),
            *(*this).isolate,
        );
    }
}

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn DeleteDeadObjects(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        moves: *const unordered_map_b4e5,
    ) {
        // After moving a source object to a new destination, overwrite the source
        // memory with a filler. This is needed for moved objects that are verified
        // by the heap verifier to have a 1-1 relation with some other object (e.g.
        // objects related to trusted space). The verifier won't compute liveness
        // and instead just iterates linearly over pages. Without this change the
        // verifier would fail on this now-dead object.
        let mut begin_1 = unordered_map_b4e5::begin_const(moves);
        let end_1 = unordered_map_b4e5::end_const(moves);
        while !__Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let src = __Cr_get_T_610_76855::<Tagged_HeapObject, Tagged_HeapObject>(&raw mut parts);
            rt::check!(!HeapLayout::InReadOnlySpace(*src), V8_Fatal, c"!HeapLayout::InReadOnlySpace(src)");
            Heap::CreateFillerObjectAt(
                Isolate::heap(isolate),
                (*src).address(),
                HeapObject::Size((*src).op_arrow()),
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0ddd>>::op_inc(&raw mut begin_1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotionImpl_UpdatePointersVisitor {
    pub base_ObjectVisitor: ObjectVisitor,
    pub base_RootVisitor: RootVisitor,
    pub isolate_: *mut Isolate,
    pub moves_: *const unordered_map_b4e5,
    pub promoted_objects_: unordered_set_21b2,
    pub code_pointer_moves_: unordered_map_u32_u32,
    pub promoted_code_to_handle_: unordered_map_usize_CallReaction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotionImpl_UpdatePointersVisitor_vtable {
    pub destroy: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor),
    pub delete: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor),
    pub VisitPointers: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize, usize),
    pub VisitPointers_2: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize, usize),
    pub VisitInstructionStreamPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitCustomWeakPointers: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize, usize),
    pub VisitPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitPointer_2: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitCustomWeakPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitEphemeron: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, i32, usize, usize),
    pub VisitCodeTarget: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, *mut RelocInfo),
    pub VisitEmbeddedPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, *mut RelocInfo),
    pub VisitExternalReference: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, *mut RelocInfo),
    pub VisitInternalReference: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, *mut RelocInfo),
    pub VisitOffHeapTarget: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, *mut RelocInfo),
    pub VisitExternalPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, ExternalPointerSlot),
    pub VisitCppHeapPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitTrustedPointer:
        unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, TrustedPointerSlot, TrustedPointerMode),
    pub VisitProtectedPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitProtectedPointer_2: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, usize),
    pub VisitTrustedPointerTableEntry:
        unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, TrustedPointerSlot),
    pub VisitJSDispatchTableEntry: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, u32),
    pub VisitJSDispatchTableEntry_2: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize, u32),
    pub VisitMapPointer: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, usize),
    pub VisitRootPointers: unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, Root, *const i8, usize, usize),
    pub VisitCompressedRootPointers:
        unsafe fn(*mut ReadOnlyPromotionImpl_UpdatePointersVisitor, Root, *const i8, usize, usize),
}

impl rt::Destroy for ReadOnlyPromotionImpl_UpdatePointersVisitor {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReadOnlyPromotionImpl_UpdatePointersVisitor) {
        ReadOnlyPromotionImpl_UpdatePointersVisitor::dtor(this)
    }
}

pub static ReadOnlyPromotionImpl_UpdatePointersVisitor_VTABLE: rt::Const<(
    rt::VTable<ReadOnlyPromotionImpl_UpdatePointersVisitor_vtable>,
    rt::VTable<RootVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ReadOnlyPromotionImpl_UpdatePointersVisitor_vtable {
            destroy: ReadOnlyPromotionImpl_UpdatePointersVisitor::dtor,
            delete: |p0| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitPointers: |p0, p1, p2, p3| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitPointers(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointers_2: |p0, p1, p2, p3| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitPointers_CompressedMaybeObjectSlot(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitInstructionStreamPointer: |p0, p1, p2| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitInstructionStreamPointer(
                    p0,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointers: |p0, p1, p2, p3| unsafe {
                ObjectVisitor::VisitCustomWeakPointers(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                    rt::same_bytes(p3),
                )
            },
            VisitPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitPointer_CompressedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitCustomWeakPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCustomWeakPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitEphemeron: |p0, p1, p2, p3, p4| unsafe {
                ObjectVisitor::VisitEphemeron(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCodeTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCodeTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitEmbeddedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitEmbeddedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitExternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitInternalReference: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitInternalReference(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitOffHeapTarget: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitOffHeapTarget(p0 as *mut ObjectVisitor, rt::same_bytes(p1), p2)
            },
            VisitExternalPointer: |p0, p1, p2| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitExternalPointer(p0, rt::same_bytes(p1), p2)
            },
            VisitCppHeapPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitCppHeapPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitTrustedPointer: |p0, p1, p2, p3| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitTrustedPointer(p0, rt::same_bytes(p1), p2, p3)
            },
            VisitProtectedPointer: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer(p0 as *mut ObjectVisitor, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            VisitProtectedPointer_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitProtectedPointer_ProtectedMaybeObjectSlot(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitTrustedPointerTableEntry: |p0, p1, p2| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitTrustedPointerTableEntry(p0, rt::same_bytes(p1), p2)
            },
            VisitJSDispatchTableEntry: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitJSDispatchTableEntry_2: |p0, p1, p2| unsafe {
                ObjectVisitor::VisitJSDispatchTableEntry_Tagged_InstructionStream(
                    p0 as *mut ObjectVisitor,
                    rt::same_bytes(p1),
                    rt::same_bytes(p2),
                )
            },
            VisitMapPointer: |p0, p1| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitMapPointer(p0, rt::same_bytes(p1))
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitRootPointers(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitCompressedRootPointers(
                    p0,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
        },
    },
    rt::VTable {
        offset_to_top: -8,
        type_info: std::ptr::null(),
        slots: RootVisitor_vtable {
            destroy: |p0| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::dtor(
                    (p0 as *mut u8).sub(8) as *mut ReadOnlyPromotionImpl_UpdatePointersVisitor
                )
            },
            delete: |p0| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::dtor(
                    (p0 as *mut u8).sub(8) as *mut ReadOnlyPromotionImpl_UpdatePointersVisitor
                );
                rt::operator_delete((p0 as *mut u8).sub(8) as *mut rt::c_void);
            },
            VisitRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitRootPointers(
                    (p0 as *mut u8).sub(8) as *mut ReadOnlyPromotionImpl_UpdatePointersVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRootPointer: |p0, p1, p2, p3| unsafe { RootVisitor::VisitRootPointer(p0, p1, p2, rt::same_bytes(p3)) },
            VisitCompressedRootPointers: |p0, p1, p2, p3, p4| unsafe {
                ReadOnlyPromotionImpl_UpdatePointersVisitor::VisitCompressedRootPointers(
                    (p0 as *mut u8).sub(8) as *mut ReadOnlyPromotionImpl_UpdatePointersVisitor,
                    p1,
                    p2,
                    rt::same_bytes(p3),
                    rt::same_bytes(p4),
                )
            },
            VisitRunningCode: |p0, p1, p2| unsafe {
                RootVisitor::VisitRunningCode(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
            Synchronize: |p0, p1| unsafe { RootVisitor::Synchronize(p0, p1) },
            collector: |p0| unsafe { RootVisitor::collector(p0) },
        },
    },
));

impl ReadOnlyPromotionImpl_UpdatePointersVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_usize_CallReaction::__Cr_dtor_0fbf7(&raw mut (*this).promoted_code_to_handle_);
        unordered_map_u32_u32::__Cr_dtor_0fbf7(&raw mut (*this).code_pointer_moves_);
        unordered_set_21b2::__Cr_dtor_eee2f(&raw mut (*this).promoted_objects_);
        RootVisitor::dtor(&raw mut (*this).base_RootVisitor);
        ObjectVisitor::dtor(this as *mut ObjectVisitor);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, moves: *const unordered_map_b4e5) {
        *(this as *mut ObjectVisitor) = ObjectVisitor::new();
        (*this).base_RootVisitor = RootVisitor::new();
        (*this).base_ObjectVisitor.vptr =
            &raw const ReadOnlyPromotionImpl_UpdatePointersVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_RootVisitor.vptr =
            &raw const ReadOnlyPromotionImpl_UpdatePointersVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).moves_ = moves;
        (*this).promoted_objects_ = unordered_set_21b2::new();
        (*this).code_pointer_moves_ = unordered_map_u32_u32::new();
        (*this).promoted_code_to_handle_ = unordered_map_usize_CallReaction::new();
        let mut begin_1 = unordered_map_b4e5::begin_const((*this).moves_);
        let end_1 = unordered_map_b4e5::end_const((*this).moves_);
        while !__Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let dst = __Cr_get_T_610_04e97::<Tagged_HeapObject, Tagged_HeapObject>(&raw mut parts);
            unordered_set_21b2::emplace_Tagged_HeapObject_ref(&raw mut (*this).promoted_objects_, dst);
            if IsExposedTrustedObject(*dst) {
                Self::PromoteTrustedPointerEntryFor(
                    this,
                    TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(*dst, SourceLocation::CurrentIfDebug()),
                );
            }
            __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_0ddd>>::op_inc(&raw mut begin_1);
        }
    }

    /// The RootVisitor interface.
    #[inline]
    pub unsafe fn VisitRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: FullObjectSlot,
        end: FullObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::ProcessSlot(this, root, slot);
            SlotBase_FullObjectSlot_usize_8::op_post_inc::<{ internal_kSlotDataSize_e5c4a }>(&raw mut slot.base, 0);
        }
    }

    /// The ObjectVisitor interface.
    #[inline]
    pub unsafe fn VisitPointers_CompressedMaybeObjectSlot(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedMaybeObjectSlot,
        end: CompressedMaybeObjectSlot,
    ) {
        let mut slot = start;
        while slot.base.op_lt(end.base) {
            Self::ProcessSlot_Tagged_HeapObject(this, host, slot);
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_post_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot.base,
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn VisitPointers(
        this: *mut Self,
        host: Tagged_HeapObject,
        start: CompressedObjectSlot,
        end: CompressedObjectSlot,
    ) {
        Self::VisitPointers_CompressedMaybeObjectSlot(
            this,
            host,
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(start.base),
            CompressedMaybeObjectSlot::new_T::<CompressedObjectSlot>(end.base),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(
        this: *mut Self,
        host: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        slot: OffHeapCompressedObjectSlot<ExternalCodeCompressionScheme>,
    ) {
        // InstructionStream objects never move to RO space.
    }

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        Self::ProcessSlot_Tagged_HeapObject(
            this,
            host,
            HeapObject::RawMaybeWeakField(host.op_arrow(), offset_of!(HeapObject, map_) as i32),
        );
    }

    #[inline]
    pub unsafe fn VisitExternalPointer(this: *mut Self, host: Tagged_HeapObject, mut slot: ExternalPointerSlot) {
        if __Cr_op_eq_T_T_6fbb5::<Tagged_HeapObject, Tagged_HeapObject>(
            unordered_set_21b2::find_Tagged_HeapObject_ref(&raw mut (*this).promoted_objects_, &raw const host),
            unordered_set_21b2::__Cr_end_58833(&raw mut (*this).promoted_objects_),
        ) {
            return;
        }
        // If we reach here, `host` is a moved object with external pointer slots
        // located in RO space. To preserve the 1:1 relation between slots and
        // table entries, allocate a new entry (in
        // read_only_external_pointer_space) now.
        let slot_value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        // `slot` can have a tag range, but for slot.init below we need an exact
        // tag. Therefore we load the actual tag of the slot. However, we do that
        // only if there is actually a value stored in the slot. If not, then the
        // slot is uninitialized, and so far code with tag ranges only handles
        // initialized slots. Therefore we can use the exact tag of the slot.
        let tag: ExternalPointerTag = if slot_value != 0 {
            ExternalPointerSlot::load_tag(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_))
        } else {
            slot.exact_tag()
        };
        ExternalPointerSlot::init(
            &raw mut slot,
            IsolateForSandbox::new_Isolate((*this).isolate_),
            host,
            slot_value,
            tag,
        );
        if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
            Self::LogUpdatedExternalPointerTableEntry(this, host, slot, slot_value);
        }
    }

    #[inline]
    pub unsafe fn VisitTrustedPointer(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        mode: TrustedPointerMode,
    ) {
        Self::VisitCodePointer(this, host, slot);
    }

    #[inline]
    pub unsafe fn VisitTrustedPointerTableEntry(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        Self::VisitCodePointer(this, host, slot);
    }

    #[inline]
    pub unsafe fn VisitCompressedRootPointers(
        this: *mut Self,
        root: Root,
        description: *const i8,
        start: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
        end: OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>,
    ) {
        // We shouldn't have moved any string table contents (which is what
        // OffHeapObjectSlot currently refers to).
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            'next: {
                let o = slot
                    .base
                    .internal_load_PtrComprCageBase_const_df077(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
                if !IsHeapObject(o) {
                    break 'next;
                }
                rt::check!(
                    !Contains((*this).moves_, Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug())),
                    V8_Fatal,
                    c"!Contains(*moves_, Cast<HeapObject>(o))"
                );
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_post_inc::<{ internal_kSlotDataSize_4d82c }>(
                &raw mut slot.base.base,
                0,
            );
        }
    }

    #[inline]
    pub unsafe fn ZapOldCodePointerTableEntries(this: *mut Self) {
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TagRange::new(kCodeTrustedPointerTag),
        );
        let mut begin_1 = unordered_map_u32_u32::begin(&raw mut (*this).code_pointer_moves_);
        let end_1 = unordered_map_u32_u32::end(&raw mut (*this).code_pointer_moves_);
        while !__Cr_op_eq_T_T_95895::<u32, u32>(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let old_handle = __Cr_get_T_610_76855::<u32, u32>(&raw mut parts);
            TrustedPointerTable::Zap(tpt, *old_handle);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_6bfd>>::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ProcessSlot(this: *mut Self, root: Root, slot: FullObjectSlot) {
        let old_slot_value_obj = slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        if !IsHeapObject(old_slot_value_obj) {
            return;
        }
        let old_slot_value = Cast_HeapObject_Object_Tagged(old_slot_value_obj, SourceLocation::CurrentIfDebug());
        let it = unordered_map_b4e5::find_Tagged_HeapObject_ref_const((*this).moves_, &raw const old_slot_value);
        if __Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(
            it,
            unordered_map_b4e5::end_const((*this).moves_),
        ) {
            return;
        }
        let new_slot_value = (*it.op_arrow()).second;
        slot.store(Tagged_Object::new_TaggedImpl_1_usize(new_slot_value.base));
        if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
            Self::LogUpdatedPointer(this, root, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn ProcessSlot_Tagged_HeapObject(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
    ) {
        let old_value = slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        let mut old_slot_value = Tagged_HeapObject::new();
        if !old_value
            .base
            .GetHeapObject_Tagged_HeapObject_ptr_const::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                &raw mut old_slot_value,
            )
        {
            return;
        }
        let it = unordered_map_b4e5::find_Tagged_HeapObject_ref_const((*this).moves_, &raw const old_slot_value);
        if __Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(
            it,
            unordered_map_b4e5::end_const((*this).moves_),
        ) {
            return;
        }
        let new_slot_value = (*it.op_arrow()).second;
        slot.store(if old_value.base.IsWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>() {
            Tagged_MaybeObject::new_Weak_HeapObject(MakeWeak_HeapObject(new_slot_value))
        } else {
            Tagged_MaybeObject::new_HeapObject(new_slot_value)
        });
        if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
            Self::LogUpdatedPointer_Tagged_HeapObject(this, host, slot, old_slot_value, new_slot_value);
        }
    }

    #[inline]
    pub unsafe fn VisitCodePointer(this: *mut Self, host: Tagged_HeapObject, slot: TrustedPointerSlot) {
        let old_handle = slot.Relaxed_LoadHandle();
        if old_handle == kNullTrustedPointerHandle {
            return;
        }
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            slot.tag_range(),
        );
        let old_obj_addr = TrustedPointerTable::Get(tpt, old_handle, slot.tag_range());
        let old_obj =
            Cast_HeapObject_Object_Tagged(Tagged_Object::new_usize(old_obj_addr), SourceLocation::CurrentIfDebug());
        let it = unordered_map_b4e5::find_Tagged_HeapObject_ref_const((*this).moves_, &raw const old_obj);
        if !__Cr_op_eq_T_T_7a4cb::<Tagged_HeapObject, Tagged_HeapObject>(
            it,
            unordered_map_b4e5::end_const((*this).moves_),
        ) {
            let promoted_obj = TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(
                (*it.op_arrow()).second,
                SourceLocation::CurrentIfDebug(),
            );
            let it2 = unordered_map_usize_CallReaction::__Cr_find_usize_ref_ddded(
                &raw mut (*this).promoted_code_to_handle_,
                &promoted_obj.base.address(),
            );
            if !__Cr_op_eq_T_T_95895::<usize, u32>(
                it2,
                unordered_map_usize_CallReaction::end(&raw mut (*this).promoted_code_to_handle_),
            ) {
                let new_handle = (*it2.op_arrow()).second;
                slot.Relaxed_StoreHandle(new_handle);
                if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
                    Self::LogUpdatedCodePointerTableEntry(this, host, slot, old_handle, new_handle);
                }
            }
        } else if HeapLayout::InReadOnlySpace(old_obj) {
            let new_handle = ExposedTrustedObject::self_trusted_pointer_handle(
                TrustedCast_Tagged_HeapObject::<ExposedTrustedObject>(old_obj, SourceLocation::CurrentIfDebug())
                    .op_arrow(),
            );
            slot.Relaxed_StoreHandle(new_handle);
            if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
                Self::LogUpdatedCodePointerTableEntry(this, host, slot, old_handle, new_handle);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn PromoteTrustedPointerEntryFor(
        this: *mut Self,
        obj: internal_Tagged_c3d49<ExposedTrustedObject, Tagged_HeapObject>,
    ) {
        // If we reach here, `obj` is a moved ExposedTrustedObject located in RO
        // space.
        {
            rt::check!(HeapLayout::InReadOnlySpace(obj.base), V8_Fatal, c"HeapLayout::InReadOnlySpace(obj)");
        }
        let instance_type = Map::instance_type(HeapObject::map(obj.op_arrow() as *const HeapObject).op_arrow());
        let shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(HeapLayout::InAnySharedSpace(obj.base));
        let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
        let slot = HeapObject::RawTrustedPointerField(
            obj.op_arrow() as *const HeapObject,
            offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
            TagRange::new(tag),
        );
        let mut old_handle = slot.Relaxed_LoadHandle();
        if old_handle == kNullTrustedPointerHandle {
            return;
        }
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TagRange::new(tag),
        );
        // To preserve the 1:1 relation between slots and table entries,
        // allocate a new entry (in the trusted_pointer_space of the RO heap) now.
        // The slot will be updated later, when the object is visited.
        let space = IsolateForSandbox::GetTrustedPointerTableSpaceFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TagRange::new(tag),
            slot.base.address(),
        );
        rt::local!(no_js, DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(no_js, (*this).isolate_);
        let _no_js = rt::guard(no_js);
        rt::local!(scope, TrustedPointerPublishingScope);
        TrustedPointerPublishingScope::ctor(scope, (*this).isolate_, no_js);
        let _scope = rt::guard(scope);
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*tpt).base.base.base));
        let mut new_handle =
            TrustedPointerTable::AllocateAndInitializeEntry(tpt, space, obj.base.base.ptr(), tag, scope);
        TrustedPointerPublishingScope::MarkSuccess(scope);
        unordered_map_u32_u32::emplace_u32_ref(
            &raw mut (*this).code_pointer_moves_,
            &raw mut old_handle,
            &raw mut new_handle,
        );
        unordered_map_usize_CallReaction::emplace_usize_ref::<usize>(
            &raw mut (*this).promoted_code_to_handle_,
            &mut obj.base.address(),
            &raw mut new_handle,
        );
        if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
            if internal_Is_T_202_6239f::<ExposedTrustedObject>(obj) {
                ReadOnlyPromotionImpl::LogPromotedCodePointerTableEntry(
                    internal_TrustedCast_T_SourceLocation_390_8b37f::<ExposedTrustedObject, Code>(
                        obj,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    old_handle,
                    new_handle,
                );
            }
        }
    }

    #[inline]
    pub unsafe fn LogUpdatedPointer(
        this: *mut Self,
        root: Root,
        slot: FullObjectSlot,
        old_slot_value: Tagged_HeapObject,
        new_slot_value: Tagged_HeapObject,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_i32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            cout.p(),
                                            c"ro-promotion: updated pointer {root ".as_ptr(),
                                        ),
                                        root,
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
    pub unsafe fn LogUpdatedPointer_Tagged_HeapObject(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        old_slot_value: Tagged_HeapObject,
        new_slot_value: Tagged_HeapObject,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_void_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            cout.p(),
                                            c"ro-promotion: updated pointer {host ".as_ptr(),
                                        ),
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
    pub unsafe fn LogUpdatedExternalPointerTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: ExternalPointerSlot,
        slot_value: usize,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    cout.p(),
                                    c"ro-promotion: updated external pointer slot {host ".as_ptr(),
                                ),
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
    pub unsafe fn LogUpdatedCodePointerTableEntry(
        this: *mut Self,
        host: Tagged_HeapObject,
        slot: TrustedPointerSlot,
        old_handle: u32,
        new_handle: u32,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_void_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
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

impl ReadOnlyPromotionImpl {
    #[inline]
    pub unsafe fn LogPromotedObject(src: Tagged_HeapObject, dst: Tagged_HeapObject) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_void_ptr(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"ro-promotion: promoted object {from ".as_ptr()),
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
    pub unsafe fn LogPromotedCodePointerTableEntry(
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        old_handle: u32,
        new_handle: u32,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    cout.p(),
                                    c"ro-promotion: promoted code pointer table entry {code ".as_ptr(),
                                ),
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
    pub unsafe fn Promote(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        no_gc: *const internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        // Visit the mutable heap and determine the set of objects that can be
        // promoted to RO space.
        let mut promotees = rt::room!(vector_Tagged_HeapObject);
        Committee::DeterminePromotees_Isolate_ptr(&raw mut promotees, isolate, *no_gc, safepoint_scope);
        let _promotees = rt::guard(&raw mut promotees);
        // Physically copy promotee objects to RO space and track all object moves.
        let mut moves = unordered_map_b4e5::new();
        let _moves = rt::guard(&raw mut moves);
        ReadOnlyPromotionImpl::CopyToReadOnlyHeap(isolate, &raw const promotees, &raw mut moves);
        // Update all references to moved objects to point at their new location in
        // RO space.
        ReadOnlyPromotionImpl::UpdatePointers(isolate, safepoint_scope, &raw const moves);
        ReadOnlyPromotionImpl::DeleteDeadObjects(isolate, safepoint_scope, &raw const moves);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadOnlyPromotion {
    pub _empty: u8,
}
