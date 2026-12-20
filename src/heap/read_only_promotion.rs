// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-promotion.cc, src/heap/read-only-promotion.h

use crate::builtin_definitions::builtin;
use crate::imports::cout;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::v8_internal::{ExternalPointerTag, kNullTrustedPointerHandle};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::base::enum_set::EnumSet_SkipRoot;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::strong_alias::{ClearFreedMemoryMode, JSDispatchHandle, SafeHeapObjectSize, SharedFlag};
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference_encoder::ExternalReferenceEncoder;
use crate::src::codegen::reloc_info::RelocInfo;
use crate::src::common::assert_scope::{DisallowGarbageCollection, DisallowJavascriptExecution};
use crate::src::common::globals::{PtrComprCageBase, TrustedPointerMode, kAcquireLoad, kTaggedAligned};
use crate::src::copies::base::logging::CmpNEImpl_Builtin_Builtin;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator_d0c6, op_eq___hash_const_iterator_d0c6_ref, op_ne___hash_const_iterator_d0c6_ref,
};
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Tagged_HeapObject_ptr;
use crate::src::copies::lib::__optional::optional::{optional_AllocationType, optional_Tagged_HeapObject};
use crate::src::copies::lib::__utility::pair::{
    get_0_2fbd, get_0_const_u32_u32, get_0_f34b, get_1_5873, get_1_6482, get_1_const_u32_u32,
};
use crate::src::copies::lib::__vector::vector::vector_Tagged_HeapObject;
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_88bd, __hash_map_iterator_95a2, op_eq___hash_map_const_iterator_88bd_ref,
    op_eq___hash_map_iterator_9483_ref, op_eq___hash_map_iterator_95a2_ref, unordered_map_b4e5, unordered_map_u32_u32,
    unordered_map_usize_u32,
};
use crate::src::copies::lib::unordered_set::unordered_set_21b2;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::heap::{
    EmbedderStackStateScope, Heap, HeapObjectIterator, embedder_stack_state_origin, heap_iterate_roots_mode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::safepoint::SafepointScope;
use crate::src::heap::visit_object::VisitObject;
use crate::src::objects::casting::{
    Cast_11b0, Cast_26ba, Cast_AccessCheckInfo_b8ae, Cast_AccessorInfo_HeapObject_Tagged,
    Cast_ArrayList_HeapObject_Tagged, Cast_CodeWrapper_HeapObject_Tagged, Cast_HeapObject_Object_Tagged,
    Cast_InterceptorInfo_77c6, Cast_JSExternalObject_d129, Cast_ScopeInfo_HeapObject_Tagged,
    Cast_Symbol_HeapObject_Tagged, Cast_d483, Cast_ee0f, Is_Code_ExposedTrustedObject,
    TrustedCast_Code_ExposedTrustedObject_Tagged, TrustedCast_Code_HeapObject_Tagged, TrustedCast_cd9e,
    TryCast_TemplateInfo_HeapObject_Tagged,
};
use crate::src::objects::code::{Code, CodeWrapper};
use crate::src::objects::compressed_slots::{
    CompressedMaybeObjectSlot, CompressedObjectSlot, InstructionStreamSlot, OffHeapObjectSlot,
};
use crate::src::objects::heap_object::{HeapObject, IsCode_Tagged_HeapObject, IsExposedTrustedObject};
use crate::src::objects::instance_type::{
    IsAccessCheckInfo_InstanceType, IsAccessorInfo_InstanceType, IsArrayList_InstanceType, IsCodeWrapper_InstanceType,
    IsCode_InstanceType, IsFunctionTemplateInfo_InstanceType, IsFunctionTemplateRareData_InstanceType,
    IsInterceptorInfo_InstanceType, IsJSExternalObject_InstanceType, IsObjectTemplateInfo_InstanceType,
    IsScopeInfo_InstanceType, IsSharedFunctionInfo_InstanceType, IsSymbol_InstanceType,
};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::objects::op_shl_InstanceType;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::slots::{
    ExternalPointerSlot, FullObjectSlot, SlotBase_CompressedMaybeObjectSlot_u32_4, SlotBase_FullObjectSlot_usize_8,
    SlotBase_OffHeapObjectSlot_u32_4, TrustedPointerSlot,
};
use crate::src::objects::tagged::{
    MakeWeak_HeapObject, Tagged_AccessCheckInfo, Tagged_AccessorInfo, Tagged_ArrayList, Tagged_Code,
    Tagged_CodeWrapper, Tagged_ExposedTrustedObject, Tagged_FunctionTemplateInfo, Tagged_FunctionTemplateRareData,
    Tagged_HeapObject, Tagged_InterceptorInfo, Tagged_JSExternalObject, Tagged_MaybeObject, Tagged_Object,
    Tagged_ObjectTemplateInfo, Tagged_ScopeInfo, Tagged_SharedFunctionInfo, Tagged_Symbol, Tagged_TemplateInfo,
};
use crate::src::objects::templates::TemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::visitors::{ObjectVisitor, Root, RootVisitor, RootVisitor_vtable};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::js_dispatch_table::JSDispatchTable;
use crate::src::sandbox::segmented_table::SegmentedTableBase_UnsealReadOnlySegmentScope;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTable;
use crate::src::sandbox::trusted_pointer_tag::{TrustedPointerTagFromInstanceType, kCodeTrustedPointerTag};
use crate::src::utils::ostreams::{AsHex, op_shl};
use std::mem::offset_of;

pub unsafe fn Contains_unordered_set_21b2_ref(s: *const unordered_set_21b2, o: Tagged_HeapObject) -> bool {
    unordered_set_21b2::count(s, &raw const o) != 0
}

pub unsafe fn Contains(s: *const unordered_map_b4e5, o: Tagged_HeapObject) -> bool {
    unordered_map_b4e5::count(s, &raw const o) != 0
}

pub type PromoRecommendation = i32;
pub mod promo_recommendation {
    pub const kReject: i32 = 0;
    pub const kPromote: i32 = 1;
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
        unordered_set_21b2::dtor(&raw mut (*this).promo_deferred_);
        unordered_set_21b2::dtor(&raw mut (*this).promo_rejected_);
        unordered_set_21b2::dtor(&raw mut (*this).promo_accepted_);
    }

    #[inline]
    pub unsafe fn DeterminePromotees_Isolate_ptr(
        ret: *mut vector_Tagged_HeapObject,
        isolate: *mut Isolate,
        no_gc: DisallowGarbageCollection,
        safepoint_scope: *const SafepointScope,
    ) {
        {
            rt::large_temp!(t_1, Self);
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
        let mut it = rt::room!(HeapObjectIterator);
        HeapObjectIterator::ctor_SafepointScope_ref(
            &raw mut it,
            Isolate::heap((*this).isolate_),
            safepoint_scope,
            HeapObjectIterator::kNoFiltering,
        );
        let _it = rt::guard(&raw mut it);
        let mut o = HeapObjectIterator::Next(&raw mut it);
        while !o.is_null() {
            'next: {
                // Note that cycles prevent us from promoting/rejecting each subgraph as
                // we visit it, since locally we cannot determine whether the deferred
                // decision on the 'cycle object' will be 'promote' or 'reject'. This
                // could be solved if necessary (with more complex code), but for now
                // there are no performance issues.
                let mut accepted_subgraph = unordered_set_21b2::new();
                let _accepted_subgraph = rt::guard(&raw mut accepted_subgraph);
                let mut accepted_subgraph_list = vector_Tagged_HeapObject::new();
                let _accepted_subgraph_list = rt::guard(&raw mut accepted_subgraph_list);
                let mut visited = unordered_set_21b2::new();
                let _visited = rt::guard(&raw mut visited);
                if !Self::EvaluateSubgraph(
                    this,
                    optional_Tagged_HeapObject::new(nullopt),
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
                    unordered_set_21b2::begin(&raw mut accepted_subgraph),
                    unordered_set_21b2::end(&raw mut accepted_subgraph),
                );
                vector_Tagged_HeapObject::insert_7f28(
                    &raw mut promo_accepted_list,
                    __wrap_iter_const_Tagged_HeapObject_ptr::new_Tagged_HeapObject_ptr_0(
                        vector_Tagged_HeapObject::end(&raw mut promo_accepted_list),
                    ),
                    vector_Tagged_HeapObject::begin(&raw mut accepted_subgraph_list),
                    vector_Tagged_HeapObject::end(&raw mut accepted_subgraph_list),
                );
            }
            o = HeapObjectIterator::Next(&raw mut it);
        }
        if (*v8_flags.p()).trace_read_only_promotion.to_bool() {
            let mut begin_1 = unordered_set_21b2::begin(&raw mut (*this).promo_deferred_);
            let end_1 = unordered_set_21b2::end(&raw mut (*this).promo_deferred_);
            while op_ne___hash_const_iterator_d0c6_ref(begin_1, end_1) {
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
        vector_Tagged_HeapObject::reserve(ret, vector_Tagged_HeapObject::size(&raw const promo_accepted_list));
        for o in rt::values(
            vector_Tagged_HeapObject::begin(&raw mut promo_accepted_list).__i_,
            vector_Tagged_HeapObject::end(&raw mut promo_accepted_list).__i_,
        ) {
            if Contains_unordered_set_21b2_ref(&raw const seen_promotees, o) {
                continue;
            }
            unordered_set_21b2::insert(&raw mut seen_promotees, &raw const o);
            vector_Tagged_HeapObject::push_back(ret, &raw const o);
        }
        let _cmp = CmpEQImpl_usize_usize(
            vector_Tagged_HeapObject::size(ret),
            unordered_set_21b2::size(&raw const (*this).promo_accepted_),
        );
        rt::check!(_cmp, V8_Fatal, c"promotees.size() == promo_accepted_.size()");
        _promotees.forget();
    }

    // Returns `false` if the subgraph rooted at `o` is rejected.
    // Returns `true` if it is accepted, or if we've reached a cycle and `o`
    // will be processed further up the callchain.
    #[inline]
    pub unsafe fn EvaluateSubgraph(
        this: *mut Self,
        maybe_host: optional_Tagged_HeapObject,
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
        unordered_set_21b2::insert(visited, &raw const o);
        let recommendation = Self::GetPromoRecommendation(this, (*this).isolate_, o);
        match recommendation {
            promo_recommendation::kPromote => {}
            promo_recommendation::kReject => {
                let parts = unordered_set_21b2::insert(&raw mut (*this).promo_rejected_, &raw const o);
                let it: *const __hash_const_iterator_d0c6 = get_0_2fbd(&raw const parts);
                let inserted: *const bool = get_1_6482(&raw const parts);
                if (*v8_flags.p()).trace_read_only_promotion.to_bool() && *inserted {
                    Self::LogRejectedPromotionForFailedPredicate(o);
                }
                return false;
            }
            promo_recommendation::kMatchHost => {
                if !maybe_host.base.base.base.base.base.has_value() {
                    unordered_set_21b2::insert(&raw mut (*this).promo_deferred_, &raw const o);
                    unordered_set_21b2::erase(visited, &raw const o);
                    return false;
                }
                // This object is referenced by another promotion candidate, so
                // let this one be promoted too.
                unordered_set_21b2::erase(&raw mut (*this).promo_deferred_, &raw const o);
            }
            _ => {}
        }
        // Recurse into outgoing pointers.
        let mut v = Committee_CandidateVisitor::new(this, accepted_subgraph, visited, promotees, maybe_host);
        VisitObject((*this).isolate_, o, &raw mut v as *mut ObjectVisitor);
        if !Committee_CandidateVisitor::all_slots_are_promo_candidates(&raw const v) {
            let parts_2 = unordered_set_21b2::insert(&raw mut (*this).promo_rejected_, &raw const o);
            let it: *const __hash_const_iterator_d0c6 = get_0_2fbd(&raw const parts_2);
            let inserted: *const bool = get_1_6482(&raw const parts_2);
            if (*v8_flags.p()).trace_read_only_promotion.to_bool() && *inserted {
                Self::LogRejectedPromotionForInvalidSubgraph(
                    this,
                    o,
                    Committee_CandidateVisitor::first_rejected_slot_offset(&raw const v),
                );
            }
            let mut info = Tagged_TemplateInfo::new();
            if TryCast_TemplateInfo_HeapObject_Tagged(o, &raw mut info) {
                rt::check!(!TemplateInfo::should_promote_to_read_only(info.op_arrow()), V8_Fatal, c"v8::Template was asked to be promoted to read only space but it wasn't possible. Use --trace-read-only-promotion for debugging.");
            }
            return false;
        }
        unordered_set_21b2::insert(accepted_subgraph, &raw const o);
        vector_Tagged_HeapObject::push_back(promotees, &raw const o);
        true
    }

    #[inline]
    pub unsafe fn GetPromoRecommendation(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_HeapObject,
    ) -> PromoRecommendation {
        let itype = Map::instance_type(HeapObject::map(o.op_arrow()).op_arrow());
        if IsAccessCheckInfo_InstanceType(itype) {
            Self::GetPromoRecommendationAccessCheckInfo(
                committee,
                isolate,
                Cast_AccessCheckInfo_b8ae(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsAccessorInfo_InstanceType(itype) {
            Self::GetPromoRecommendationAccessorInfo(
                committee,
                isolate,
                Cast_AccessorInfo_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsArrayList_InstanceType(itype) {
            Self::GetPromoRecommendationArrayList(
                committee,
                isolate,
                Cast_ArrayList_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsCode_InstanceType(itype) {
            Self::GetPromoRecommendationCode(
                committee,
                isolate,
                TrustedCast_Code_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsCodeWrapper_InstanceType(itype) {
            Self::GetPromoRecommendationCodeWrapper(
                committee,
                isolate,
                Cast_CodeWrapper_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsJSExternalObject_InstanceType(itype) {
            Self::GetPromoRecommendationJSExternalObject(
                committee,
                isolate,
                Cast_JSExternalObject_d129(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsObjectTemplateInfo_InstanceType(itype) {
            Self::GetPromoRecommendationObjectTemplateInfo(
                committee,
                isolate,
                Cast_ee0f(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsFunctionTemplateInfo_InstanceType(itype) {
            Self::GetPromoRecommendationFunctionTemplateInfo(
                committee,
                isolate,
                Cast_26ba(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsFunctionTemplateRareData_InstanceType(itype) {
            Self::GetPromoRecommendationFunctionTemplateRareData(
                committee,
                isolate,
                Cast_11b0(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsInterceptorInfo_InstanceType(itype) {
            Self::GetPromoRecommendationInterceptorInfo(
                committee,
                isolate,
                Cast_InterceptorInfo_77c6(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsScopeInfo_InstanceType(itype) {
            Self::GetPromoRecommendationScopeInfo(
                committee,
                isolate,
                Cast_ScopeInfo_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsSharedFunctionInfo_InstanceType(itype) {
            Self::GetPromoRecommendationSharedFunctionInfo(
                committee,
                isolate,
                Cast_d483(o, SourceLocation::CurrentIfDebug()),
            )
        } else if IsSymbol_InstanceType(itype) {
            Self::GetPromoRecommendationSymbol(
                committee,
                isolate,
                Cast_Symbol_HeapObject_Tagged(o, SourceLocation::CurrentIfDebug()),
            )
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationAccessCheckInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_AccessCheckInfo,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationAccessorInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_AccessorInfo,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationArrayList(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_ArrayList,
    ) -> PromoRecommendation {
        promo_recommendation::kMatchHost
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationJSExternalObject(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_JSExternalObject,
    ) -> PromoRecommendation {
        promo_recommendation::kMatchHost
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationFunctionTemplateInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_FunctionTemplateInfo,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::FunctionTemplate::SealAndPrepareForPromotionToReadOnly(..).
        if TemplateInfo::should_promote_to_read_only(&raw const (*o.op_arrow()).base.base) {
            promo_recommendation::kPromote
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationFunctionTemplateRareData(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_FunctionTemplateRareData,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationCode(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_Code,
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
        o: Tagged_CodeWrapper,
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
        o: Tagged_InterceptorInfo,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationObjectTemplateInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_ObjectTemplateInfo,
    ) -> PromoRecommendation {
        // This flag is set by the embedder explicitly by calling
        // v8::ObjectTemplate::SealAndPrepareForPromotionToReadOnly(..).
        if TemplateInfo::should_promote_to_read_only(&raw const (*o.op_arrow()).base.base) {
            promo_recommendation::kPromote
        } else {
            promo_recommendation::kReject
        }
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationScopeInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_ScopeInfo,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }

    #[inline]
    pub unsafe fn GetPromoRecommendationSharedFunctionInfo(
        committee: *mut Self,
        isolate: *mut Isolate,
        o: Tagged_SharedFunctionInfo,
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
            let _cmp = CmpNEImpl_Builtin_Builtin(SharedFunctionInfo::builtin_id(o.op_arrow()), builtin::CompileLazy);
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
        o: Tagged_Symbol,
    ) -> PromoRecommendation {
        promo_recommendation::kPromote
    }
}

// Recurses into all tagged slots of an object and tracks whether predicates
// failed on any part of the subgraph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Committee_CandidateVisitor {
    pub base: ObjectVisitor,
    pub committee_: *mut Committee,
    pub accepted_subgraph_: *mut unordered_set_21b2,
    pub visited_: *mut unordered_set_21b2,
    pub promotees_: *mut vector_Tagged_HeapObject,
    pub maybe_host_: optional_Tagged_HeapObject,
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
        maybe_host: optional_Tagged_HeapObject,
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
                let maybe_object: Tagged_MaybeObject =
                    slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*(*this).committee_).isolate_));
                let mut heap_object = Tagged_HeapObject::new();
                if !maybe_object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
                    break 'next;
                }
                if !Committee::EvaluateSubgraph(
                    (*this).committee_,
                    optional_Tagged_HeapObject::new_Tagged_HeapObject_ref_0(host),
                    heap_object,
                    (*this).accepted_subgraph_,
                    (*this).visited_,
                    (*this).promotees_,
                ) {
                    (*this).first_rejected_slot_offset_ = slot.base.address().wrapping_sub(host.address()) as i32;
                    return;
                }
            }
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_post_inc(&raw mut slot.base, 0);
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
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(start.base),
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(end.base),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {}

    #[inline]
    pub unsafe fn VisitMapPointer(this: *mut Self, host: Tagged_HeapObject) {
        let slot = HeapObject::RawMaybeWeakField(host.op_arrow(), offset_of!(HeapObject, map_) as i32);
        Self::VisitPointers_CompressedMaybeObjectSlot(this, host, slot, slot.base.op_add(1));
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
        let handle: u32 = slot.Relaxed_LoadHandle();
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
            optional_Tagged_HeapObject::new_Tagged_HeapObject_ref_0(host),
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
        let mut begin_1 = unordered_set_21b2::begin_const(os);
        let end_1 = unordered_set_21b2::end_const(os);
        while op_ne___hash_const_iterator_d0c6_ref(begin_1, end_1) {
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
        let maybe_object: Tagged_MaybeObject =
            slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        let mut heap_object = Tagged_HeapObject::new();
        if maybe_object.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut heap_object) {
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
            let mut dst: Tagged_HeapObject = ReadOnlySpace::AllocateRaw(
                rospace,
                *SafeHeapObjectSize::value_const(&raw const size) as i32,
                kTaggedAligned,
            )
            .ToObjectChecked();
            Heap::CopyBlock(dst.address(), src.address(), size);
            unordered_map_b4e5::emplace_cfc5(moves, &raw mut src, &raw mut dst);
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
        rt::large!(v, ReadOnlyPromotionImpl_UpdatePointersVisitor);
        ReadOnlyPromotionImpl_UpdatePointersVisitor::ctor(v, isolate, moves);
        let _v = rt::guard(v);
        // Iterate all roots.
        let mut stack_scope = rt::room!(EmbedderStackStateScope);
        EmbedderStackStateScope::ctor(
            &raw mut stack_scope,
            Isolate::heap(isolate),
            embedder_stack_state_origin::kExplicitInvocation,
            embedder_stack_state::kNoHeapPointers,
        );
        let _stack_scope = rt::guard(&raw mut stack_scope);
        Heap::IterateRoots(
            heap,
            &raw mut (*v).base_RootVisitor,
            EnumSet_SkipRoot::new(),
            heap_iterate_roots_mode::kMainIsolate,
        );
        // Iterate all objects on the mutable heap.
        // We assume that a full and precise GC has reclaimed all dead objects
        // and therefore that no filtering of unreachable objects is required here.
        let mut it = rt::room!(HeapObjectIterator);
        HeapObjectIterator::ctor_SafepointScope_ref(
            &raw mut it,
            heap,
            safepoint_scope,
            HeapObjectIterator::kNoFiltering,
        );
        let _it = rt::guard(&raw mut it);
        let mut o = HeapObjectIterator::Next(&raw mut it);
        while !o.is_null() {
            VisitObject(isolate, o, v as *mut ObjectVisitor);
            o = HeapObjectIterator::Next(&raw mut it);
        }
        // Iterate all objects we just copied into RO space.
        let mut begin_1 = unordered_map_b4e5::begin(moves);
        let end_1 = unordered_map_b4e5::end(moves);
        while !op_eq___hash_map_const_iterator_88bd_ref(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let src: *const Tagged_HeapObject = get_0_f34b(&raw mut parts);
            let dst: *mut Tagged_HeapObject = get_1_5873(&raw mut parts);
            VisitObject(isolate, *dst, v as *mut ObjectVisitor);
            __hash_map_const_iterator_88bd::op_inc(&raw mut begin_1);
        }
        ReadOnlyPromotionImpl_UpdatePointersVisitor::ZapOldCodePointerTableEntries(v);
        // Iterate all entries in the JSDispatchTable as they could contain
        // pointers to promoted Code objects.
        let jdt: *mut JSDispatchTable = Isolate::js_dispatch_table(isolate);
        JSDispatchTable::internal_IterateActiveEntriesIn_Lambda_Space_ptr_Lambda_453_ec271(
            jdt,
            Heap::js_dispatch_table_space(heap),
            ReadOnlyPromotionImpl_UpdatePointers_Lambda { jdt, moves, isolate: &raw mut isolate },
        );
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
    pub unsafe fn call(this: *const Self, handle: JSDispatchHandle) {
        let old_code = JSDispatchTable::GetCode((*this).jdt, handle);
        let it = unordered_map_b4e5::find((*this).moves, &raw const old_code.base);
        if op_eq___hash_map_const_iterator_88bd_ref(it, unordered_map_b4e5::end((*this).moves)) {
            return;
        }
        let new_code = (*it.op_arrow()).second;
        rt::check!(IsCode_Tagged_HeapObject(new_code), V8_Fatal, c"IsCode(new_code)");
        // TODO(saelo): is it worth logging something in this case?
        JSDispatchTable::SetCodeNoWriteBarrier(
            (*this).jdt,
            handle,
            TrustedCast_Code_HeapObject_Tagged(new_code, SourceLocation::CurrentIfDebug()),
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
        let mut begin_1 = unordered_map_b4e5::begin(moves);
        let end_1 = unordered_map_b4e5::end(moves);
        while !op_eq___hash_map_const_iterator_88bd_ref(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let src: *const Tagged_HeapObject = get_0_f34b(&raw mut parts);
            let dst: *mut Tagged_HeapObject = get_1_5873(&raw mut parts);
            rt::check!(!HeapLayout::InReadOnlySpace(*src), V8_Fatal, c"!HeapLayout::InReadOnlySpace(src)");
            Heap::CreateFillerObjectAt(
                Isolate::heap(isolate),
                (*src).address(),
                HeapObject::Size((*src).op_arrow()),
                ClearFreedMemoryMode::new(false),
                optional_AllocationType::new(),
            );
            __hash_map_const_iterator_88bd::op_inc(&raw mut begin_1);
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
    pub promoted_code_to_handle_: unordered_map_usize_u32,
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
        unordered_map_usize_u32::dtor(&raw mut (*this).promoted_code_to_handle_);
        unordered_map_u32_u32::dtor(&raw mut (*this).code_pointer_moves_);
        unordered_set_21b2::dtor(&raw mut (*this).promoted_objects_);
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
        (*this).promoted_code_to_handle_ = unordered_map_usize_u32::new();
        let range_1: *const unordered_map_b4e5 = (*this).moves_;
        let mut begin_1 = unordered_map_b4e5::begin(range_1);
        let end_1 = unordered_map_b4e5::end(range_1);
        while !op_eq___hash_map_const_iterator_88bd_ref(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let _src: *const Tagged_HeapObject = get_0_f34b(&raw mut parts);
            let dst: *mut Tagged_HeapObject = get_1_5873(&raw mut parts);
            unordered_set_21b2::emplace_Tagged_HeapObject_ref(&raw mut (*this).promoted_objects_, dst);
            if IsExposedTrustedObject(*dst) {
                Self::PromoteTrustedPointerEntryFor(this, TrustedCast_cd9e(*dst, SourceLocation::CurrentIfDebug()));
            }
            __hash_map_const_iterator_88bd::op_inc(&raw mut begin_1);
        }
    }

    // The RootVisitor interface.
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
            SlotBase_FullObjectSlot_usize_8::op_post_inc(&raw mut slot.base, 0);
        }
    }

    // The ObjectVisitor interface.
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
            SlotBase_CompressedMaybeObjectSlot_u32_4::op_post_inc(&raw mut slot.base, 0);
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
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(start.base),
            CompressedMaybeObjectSlot::new_CompressedObjectSlot(end.base),
        );
    }

    #[inline]
    pub unsafe fn VisitInstructionStreamPointer(this: *mut Self, host: Tagged_Code, slot: InstructionStreamSlot) {}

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
        if op_eq___hash_const_iterator_d0c6_ref(
            unordered_set_21b2::find(&raw mut (*this).promoted_objects_, &raw const host),
            unordered_set_21b2::end(&raw mut (*this).promoted_objects_),
        ) {
            return;
        }
        // If we reach here, `host` is a moved object with external pointer slots
        // located in RO space. To preserve the 1:1 relation between slots and
        // table entries, allocate a new entry (in
        // read_only_external_pointer_space) now.
        let slot_value = ExternalPointerSlot::load(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        let mut tag: ExternalPointerTag = 0;
        // `slot` can have a tag range, but for slot.init below we need an exact
        // tag. Therefore we load the actual tag of the slot. However, we do that
        // only if there is actually a value stored in the slot. If not, then the
        // slot is uninitialized, and so far code with tag ranges only handles
        // initialized slots. Therefore we can use the exact tag of the slot.
        if slot_value != 0 {
            tag = ExternalPointerSlot::load_tag(&raw mut slot, IsolateForSandbox::new_Isolate((*this).isolate_));
        } else {
            tag = slot.exact_tag();
        }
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
        start: OffHeapObjectSlot,
        end: OffHeapObjectSlot,
    ) {
        // We shouldn't have moved any string table contents (which is what
        // OffHeapObjectSlot currently refers to).
        let mut slot = start;
        while slot.base.base.op_lt(end.base.base) {
            'next: {
                let o: Tagged_Object = slot.base.load(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
                if !IsHeapObject(o) {
                    break 'next;
                }
                rt::check!(
                    !Contains((*this).moves_, Cast_HeapObject_Object_Tagged(o, SourceLocation::CurrentIfDebug())),
                    V8_Fatal,
                    c"!Contains(*moves_, Cast<HeapObject>(o))"
                );
            }
            SlotBase_OffHeapObjectSlot_u32_4::op_post_inc(&raw mut slot.base.base, 0);
        }
    }

    #[inline]
    pub unsafe fn ZapOldCodePointerTableEntries(this: *mut Self) {
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TrustedPointerTagRange::new(kCodeTrustedPointerTag),
        );
        let mut begin_1 = unordered_map_u32_u32::begin(&raw mut (*this).code_pointer_moves_);
        let end_1 = unordered_map_u32_u32::end(&raw mut (*this).code_pointer_moves_);
        while !op_eq___hash_map_iterator_95a2_ref(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            let old_handle: *const u32 = get_0_const_u32_u32(&raw mut parts);
            let _new_handle: *mut u32 = get_1_const_u32_u32(&raw mut parts);
            TrustedPointerTable::Zap(tpt, *old_handle);
            __hash_map_iterator_95a2::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ProcessSlot(this: *mut Self, root: Root, slot: FullObjectSlot) {
        let old_slot_value_obj: Tagged_Object =
            slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        if !IsHeapObject(old_slot_value_obj) {
            return;
        }
        let old_slot_value = Cast_HeapObject_Object_Tagged(old_slot_value_obj, SourceLocation::CurrentIfDebug());
        let it = unordered_map_b4e5::find((*this).moves_, &raw const old_slot_value);
        if op_eq___hash_map_const_iterator_88bd_ref(it, unordered_map_b4e5::end((*this).moves_)) {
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
        let old_value: Tagged_MaybeObject =
            slot.load_PtrComprCageBase(PtrComprCageBase::new_Isolate_ptr((*this).isolate_));
        let mut old_slot_value = Tagged_HeapObject::new();
        if !old_value.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut old_slot_value) {
            return;
        }
        let it = unordered_map_b4e5::find((*this).moves_, &raw const old_slot_value);
        if op_eq___hash_map_const_iterator_88bd_ref(it, unordered_map_b4e5::end((*this).moves_)) {
            return;
        }
        let new_slot_value = (*it.op_arrow()).second;
        slot.store(if old_value.base.IsWeak() {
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
        let old_handle: u32 = slot.Relaxed_LoadHandle();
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
        let it = unordered_map_b4e5::find((*this).moves_, &raw const old_obj);
        if !op_eq___hash_map_const_iterator_88bd_ref(it, unordered_map_b4e5::end((*this).moves_)) {
            let promoted_obj = TrustedCast_cd9e((*it.op_arrow()).second, SourceLocation::CurrentIfDebug());
            let it2 =
                unordered_map_usize_u32::find(&raw mut (*this).promoted_code_to_handle_, &promoted_obj.base.address());
            if !op_eq___hash_map_iterator_9483_ref(
                it2,
                unordered_map_usize_u32::end(&raw mut (*this).promoted_code_to_handle_),
            ) {
                let new_handle = (*it2.op_arrow()).second;
                slot.Relaxed_StoreHandle(new_handle);
                if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
                    Self::LogUpdatedCodePointerTableEntry(this, host, slot, old_handle, new_handle);
                }
            }
        } else if HeapLayout::InReadOnlySpace(old_obj) {
            let new_handle = ExposedTrustedObject::self_trusted_pointer_handle(
                TrustedCast_cd9e(old_obj, SourceLocation::CurrentIfDebug()).op_arrow(),
            );
            slot.Relaxed_StoreHandle(new_handle);
            if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
                Self::LogUpdatedCodePointerTableEntry(this, host, slot, old_handle, new_handle);
            }
            return;
        }
    }

    #[inline]
    pub unsafe fn PromoteTrustedPointerEntryFor(this: *mut Self, obj: Tagged_ExposedTrustedObject) {
        rt::check!(HeapLayout::InReadOnlySpace(obj.base), V8_Fatal, c"HeapLayout::InReadOnlySpace(obj)");
        let instance_type = Map::instance_type(HeapObject::map(&raw const (*obj.op_arrow()).base.base).op_arrow());
        let shared = SharedFlag::base_new_bool_ref_758fd(HeapLayout::InAnySharedSpace(obj.base));
        let tag = TrustedPointerTagFromInstanceType(instance_type, shared);
        let slot = HeapObject::RawTrustedPointerField(
            &raw const (*obj.op_arrow()).base.base,
            offset_of!(ExposedTrustedObject, self_trusted_pointer_) as i32,
            TrustedPointerTagRange::new(tag),
        );
        let mut old_handle: u32 = slot.Relaxed_LoadHandle();
        if old_handle == kNullTrustedPointerHandle {
            return;
        }
        let tpt = IsolateForSandbox::GetTrustedPointerTableFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TrustedPointerTagRange::new(tag),
        );
        // To preserve the 1:1 relation between slots and table entries,
        // allocate a new entry (in the trusted_pointer_space of the RO heap) now.
        // The slot will be updated later, when the object is visited.
        let space = IsolateForSandbox::GetTrustedPointerTableSpaceFor(
            &mut IsolateForSandbox::new_Isolate((*this).isolate_),
            TrustedPointerTagRange::new(tag),
            slot.base.address(),
        );
        let mut no_js = rt::room!(DisallowJavascriptExecution);
        DisallowJavascriptExecution::ctor_Isolate_ptr(&raw mut no_js, (*this).isolate_);
        let _no_js = rt::guard(&raw mut no_js);
        let mut scope = rt::room!(TrustedPointerPublishingScope);
        TrustedPointerPublishingScope::ctor(&raw mut scope, (*this).isolate_, &raw const no_js);
        let _scope = rt::guard(&raw mut scope);
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*tpt).base.base.base));
        let mut new_handle =
            TrustedPointerTable::AllocateAndInitializeEntry(tpt, space, obj.base.base.ptr(), tag, &raw mut scope);
        TrustedPointerPublishingScope::MarkSuccess(&raw mut scope);
        unordered_map_u32_u32::emplace_u32_ref_u32_ref(
            &raw mut (*this).code_pointer_moves_,
            &raw mut old_handle,
            &raw mut new_handle,
        );
        unordered_map_usize_u32::emplace_usize_u32_ref(
            &raw mut (*this).promoted_code_to_handle_,
            &mut obj.base.address(),
            &raw mut new_handle,
        );
        if (*v8_flags.p()).trace_read_only_promotion_verbose.to_bool() {
            if Is_Code_ExposedTrustedObject(obj) {
                ReadOnlyPromotionImpl::LogPromotedCodePointerTableEntry(
                    TrustedCast_Code_ExposedTrustedObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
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
    pub unsafe fn LogPromotedCodePointerTableEntry(code: Tagged_Code, old_handle: u32, new_handle: u32) {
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
    // static
    pub unsafe fn Promote(
        isolate: *mut Isolate,
        safepoint_scope: *const SafepointScope,
        no_gc: *const DisallowGarbageCollection,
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
