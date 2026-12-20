// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-map-inference.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::small_vector::{SmallVector_MapRef_8_ZoneAllocator_MapRef, base_kInlineSize_ff5f3};
use crate::src::base::vector::base_VectorOf_T_256_6f4f1;
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::flags::flags::v8_flags;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_known_node_aspects::{KnownNodeAspects, NodeInfo};
use crate::src::maglev::maglev_reducer::{
    MaglevReducer_MaglevGraphBuilder, MaglevReducer_MaglevGraphOptimizer, ReduceResult,
};
use crate::src::maglev::maglev_tracer::{TraceLogger, Tracer, trace_color};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::SmallZoneVector_MapRef_8;

/// This class is a thin wrapper around fetching and using maps known for
/// `object`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference<ReducerT> {
    pub reducer_: *mut ReducerT,
    pub object_: *mut ValueNode,
    pub node_info_: *const NodeInfo,
    pub variant_: MapInference_Variant,
}

pub type MapInference_Variant = u32;
/// Use possible_maps only if all are fresh, ie no stale unreliable maps
/// exist. In this variant, no map checks are needed since we are fully
/// protected by construction (by previous map checks, and by compilation
/// dependencies).
pub const kOnlyFresh: MapInference_Variant = 0;
/// Use all forms of possible_maps. Map checks may have to be emitted.
pub const kAll: MapInference_Variant = 1;

impl MapInference<MaglevGraphBuilder> {
    #[inline]
    pub unsafe fn new(reducer: *mut MaglevGraphBuilder, object: *mut ValueNode) -> Self {
        Self::new_Variant(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { kAll } else { kOnlyFresh },
        )
    }

    #[inline]
    pub unsafe fn new_Variant(
        reducer: *mut MaglevGraphBuilder,
        object: *mut ValueNode,
        variant: MapInference_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(MaglevGraphBuilder::known_node_aspects(reducer), object),
            variant_: variant,
        }
    }

    #[inline]
    pub unsafe fn maglev_InsertMapChecks_Zone_ptr_35219(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ == kOnlyFresh {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // We've recorded stale unstable maps. Insert map checks.
        let maps = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevGraphBuilder::is_tracing((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevGraphBuilder::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::op_shl_i8_array_ref::<42>(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    );
                }
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor::<{ base_kInlineSize_ff5f3 }>(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size::<ObjectData>(),
            );
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(maps);
            let end_1 = ZoneCompactSet::<MapRef>::end(maps);
            while begin_1.op_ne(end_1) {
                let m = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevGraphBuilder::BuildCheckMaps(
                (*this).reducer_,
                (*this).object_,
                base_VectorOf_T_256_6f4f1::<MapRef, 8, 64>(maps_vector).to_Vector_const_MapRef_MapRef(),
                __Cr_optional_15d95::<*mut ValueNode>::__Cr_new_192e9(),
                false,
                false,
            )
            .base
            .IsDoneWithAbort()
            {
                return ReduceResult::DoneWithAbort();
            }
        }
        // Maps are now fresh. Re-fetch via `TryGetMutableInfoFor` both to unshare
        // the leaf on write and because `BuildCheckMaps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = KnownNodeAspects::TryGetMutableInfoFor(
            MaglevGraphBuilder::known_node_aspects((*this).reducer_),
            (*this).object_,
        );
        NodeInfo::MarkFresh(mutable_info);
        (*this).node_info_ = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation(MaglevGraphBuilder::known_node_aspects((*this).reducer_));
        ReduceResult::Done()
    }
}

impl MapInference<MaglevReducer_MaglevGraphBuilder> {
    #[inline]
    pub unsafe fn maglev_new_MaglevReducer_MaglevGraphBuilder_ptr_ValueNode__138d6(
        reducer: *mut MaglevReducer_MaglevGraphBuilder,
        object: *mut ValueNode,
    ) -> Self {
        Self::maglev_new_MaglevReducer_MaglevGraphBuilder_ptr_ValueNode__34ab3(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { kAll } else { kOnlyFresh },
        )
    }

    #[inline]
    pub unsafe fn maglev_new_MaglevReducer_MaglevGraphBuilder_ptr_ValueNode__34ab3(
        reducer: *mut MaglevReducer_MaglevGraphBuilder,
        object: *mut ValueNode,
        variant: MapInference_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(
                MaglevReducer_MaglevGraphBuilder::maglev_known_node_aspects_eb0be(reducer),
                object,
            ),
            variant_: variant,
        }
    }

    #[inline]
    pub unsafe fn maglev_InsertMapChecks_Zone_ptr_99718(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ == kOnlyFresh {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // We've recorded stale unstable maps. Insert map checks.
        let maps = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevReducer_MaglevGraphBuilder::maglev_is_tracing_const_4407b((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevReducer_MaglevGraphBuilder::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::op_shl_i8_array_ref::<42>(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    );
                }
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor::<{ base_kInlineSize_ff5f3 }>(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size::<ObjectData>(),
            );
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(maps);
            let end_1 = ZoneCompactSet::<MapRef>::end(maps);
            while begin_1.op_ne(end_1) {
                let m = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevReducer_MaglevGraphBuilder::maglev_BuildCheckMaps_ValueNode_ptr_Vector_const_MapRef_optional_Valu_899aa((*this).reducer_, (*this).object_, base_VectorOf_T_256_6f4f1::<MapRef, 8, 64>(maps_vector).to_Vector_const_MapRef_MapRef(), __Cr_optional_15d95::<*mut ValueNode>::__Cr_new_nullopt_t_f4201(nullopt), false, false).base.IsDoneWithAbort() {
                return ReduceResult::DoneWithAbort();
            }
        }
        // Maps are now fresh. Re-fetch via `TryGetMutableInfoFor` both to unshare
        // the leaf on write and because `BuildCheckMaps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = KnownNodeAspects::TryGetMutableInfoFor(
            MaglevReducer_MaglevGraphBuilder::maglev_known_node_aspects_eb0be((*this).reducer_),
            (*this).object_,
        );
        NodeInfo::MarkFresh(mutable_info);
        (*this).node_info_ = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation(
            MaglevReducer_MaglevGraphBuilder::maglev_known_node_aspects_eb0be((*this).reducer_),
        );
        ReduceResult::Done()
    }
}

impl MapInference<MaglevReducer_MaglevGraphOptimizer> {
    #[inline]
    pub unsafe fn maglev_new_MaglevReducer_MaglevGraphOptimizer_ptr_ValueNod_139ee(
        reducer: *mut MaglevReducer_MaglevGraphOptimizer,
        object: *mut ValueNode,
    ) -> Self {
        Self::maglev_new_MaglevReducer_MaglevGraphOptimizer_ptr_ValueNod_0a435(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { kAll } else { kOnlyFresh },
        )
    }

    #[inline]
    pub unsafe fn maglev_new_MaglevReducer_MaglevGraphOptimizer_ptr_ValueNod_0a435(
        reducer: *mut MaglevReducer_MaglevGraphOptimizer,
        object: *mut ValueNode,
        variant: MapInference_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(
                MaglevReducer_MaglevGraphOptimizer::maglev_known_node_aspects_feed5(reducer),
                object,
            ),
            variant_: variant,
        }
    }

    #[inline]
    pub unsafe fn maglev_InsertMapChecks_Zone_ptr_54398(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ == kOnlyFresh {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // We've recorded stale unstable maps. Insert map checks.
        let maps = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevReducer_MaglevGraphOptimizer::maglev_is_tracing_const_8b45d((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::op_shl_i8_array_ref::<42>(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    );
                }
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor::<{ base_kInlineSize_ff5f3 }>(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size::<ObjectData>(),
            );
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(maps);
            let end_1 = ZoneCompactSet::<MapRef>::end(maps);
            while begin_1.op_ne(end_1) {
                let m = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevReducer_MaglevGraphOptimizer::maglev_BuildCheckMaps_ValueNode_ptr_Vector_const_MapRef_optional_Valu_6d450((*this).reducer_, (*this).object_, base_VectorOf_T_256_6f4f1::<MapRef, 8, 64>(maps_vector).to_Vector_const_MapRef_MapRef(), __Cr_optional_15d95::<*mut ValueNode>::__Cr_new_nullopt_t_f4201(nullopt), false, false).base.IsDoneWithAbort() {
                return ReduceResult::DoneWithAbort();
            }
        }
        // Maps are now fresh. Re-fetch via `TryGetMutableInfoFor` both to unshare
        // the leaf on write and because `BuildCheckMaps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = KnownNodeAspects::TryGetMutableInfoFor(
            MaglevReducer_MaglevGraphOptimizer::maglev_known_node_aspects_feed5((*this).reducer_),
            (*this).object_,
        );
        NodeInfo::MarkFresh(mutable_info);
        (*this).node_info_ = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation(
            MaglevReducer_MaglevGraphOptimizer::maglev_known_node_aspects_feed5((*this).reducer_),
        );
        ReduceResult::Done()
    }
}

impl<ReducerT: Copy> MapInference<ReducerT> {
    #[inline]
    pub unsafe fn HaveMaps(this: *const Self) -> bool {
        if (*this).node_info_.is_null() {
            return false;
        }
        NodeInfo::possible_maps_are_known((*this).node_info_)
    }

    #[inline]
    pub unsafe fn all_maps_are_fresh(this: *const Self) -> bool {
        Self::HaveMaps(this) && !NodeInfo::maps_are_stale((*this).node_info_)
    }

    #[inline]
    pub unsafe fn TryGetPossibleMaps(this: *const Self) -> __Cr_optional_15d95<ZoneCompactSet<MapRef>> {
        if (*this).node_info_.is_null() {
            return __Cr_optional_15d95::<ZoneCompactSet<MapRef>>::__Cr_new_0c043();
        }
        if !NodeInfo::possible_maps_are_known((*this).node_info_) {
            return __Cr_optional_15d95::<ZoneCompactSet<MapRef>>::__Cr_new_0c043();
        }
        if (*this).variant_ == kOnlyFresh && NodeInfo::maps_are_stale((*this).node_info_) {
            return __Cr_optional_15d95::<ZoneCompactSet<MapRef>>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<ZoneCompactSet<MapRef>>::__Cr_new_T_389_124fd(*NodeInfo::possible_maps(
            (*this).node_info_,
        ))
    }
}
