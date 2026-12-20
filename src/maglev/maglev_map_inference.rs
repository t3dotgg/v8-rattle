// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-map-inference.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::small_vector::SmallVector_MapRef_8_ZoneAllocator_MapRef;
use crate::src::base::vector::VectorOf_SmallZoneVector_MapRef_8_ref;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::copies::lib::__optional::optional::{optional_ValueNode_ptr, optional_ZoneCompactSet_MapRef};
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
use crate::src::zone::zone_compact_set::{ZoneCompactSet_MapRef, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::SmallZoneVector_MapRef_8;

// This class is a thin wrapper around fetching and using maps known for
// `object`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_MaglevGraphBuilder {
    pub reducer_: *mut MaglevGraphBuilder,
    pub object_: *mut ValueNode,
    pub node_info_: *const NodeInfo,
    pub variant_: MapInference_MaglevGraphBuilder_Variant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_MaglevReducer_MaglevGraphBuilder {
    pub reducer_: *mut MaglevReducer_MaglevGraphBuilder,
    pub object_: *mut ValueNode,
    pub node_info_: *const NodeInfo,
    pub variant_: MapInference_MaglevReducer_MaglevGraphBuilder_Variant,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_0366 {
    pub reducer_: *mut MaglevReducer_MaglevGraphOptimizer,
    pub object_: *mut ValueNode,
    pub node_info_: *const NodeInfo,
    pub variant_: MapInference_0366_Variant,
}

pub type MapInference_MaglevGraphBuilder_Variant = u32;
impl MapInference_MaglevGraphBuilder {
    pub const kOnlyFresh: MapInference_MaglevGraphBuilder_Variant = 0;
    pub const kAll: MapInference_MaglevGraphBuilder_Variant = 1;
}

pub type MapInference_MaglevReducer_MaglevGraphBuilder_Variant = u32;
impl MapInference_MaglevReducer_MaglevGraphBuilder {
    pub const kOnlyFresh: MapInference_MaglevReducer_MaglevGraphBuilder_Variant = 0;
    pub const kAll: MapInference_MaglevReducer_MaglevGraphBuilder_Variant = 1;
}

pub type MapInference_0366_Variant = u32;
impl MapInference_0366 {
    pub const kOnlyFresh: MapInference_0366_Variant = 0;
    pub const kAll: MapInference_0366_Variant = 1;
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn new(reducer: *mut MaglevGraphBuilder, object: *mut ValueNode) -> Self {
        Self::new_Variant(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { Self::kAll } else { Self::kOnlyFresh },
        )
    }
}

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn new(reducer: *mut MaglevReducer_MaglevGraphBuilder, object: *mut ValueNode) -> Self {
        Self::new_Variant(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { Self::kAll } else { Self::kOnlyFresh },
        )
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn new(reducer: *mut MaglevReducer_MaglevGraphOptimizer, object: *mut ValueNode) -> Self {
        Self::new_Variant(
            reducer,
            object,
            if (*v8_flags.p()).maglev_use_unreliable_maps.to_bool() { Self::kAll } else { Self::kOnlyFresh },
        )
    }
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn new_Variant(
        reducer: *mut MaglevGraphBuilder,
        object: *mut ValueNode,
        variant: MapInference_MaglevGraphBuilder_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(MaglevGraphBuilder::known_node_aspects(reducer), object),
            variant_: variant,
        }
    }
}

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn new_Variant(
        reducer: *mut MaglevReducer_MaglevGraphBuilder,
        object: *mut ValueNode,
        variant: MapInference_MaglevReducer_MaglevGraphBuilder_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(
                MaglevReducer_MaglevGraphBuilder::known_node_aspects(reducer),
                object,
            ),
            variant_: variant,
        }
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn new_Variant(
        reducer: *mut MaglevReducer_MaglevGraphOptimizer,
        object: *mut ValueNode,
        variant: MapInference_0366_Variant,
    ) -> Self {
        Self {
            reducer_: reducer,
            object_: object,
            node_info_: KnownNodeAspects::TryGetInfoFor(
                MaglevReducer_MaglevGraphOptimizer::known_node_aspects(reducer),
                object,
            ),
            variant_: variant,
        }
    }
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn HaveMaps(this: *const Self) -> bool {
        if (*this).node_info_.is_null() {
            return false;
        }
        NodeInfo::possible_maps_are_known((*this).node_info_)
    }
}

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn HaveMaps(this: *const Self) -> bool {
        if (*this).node_info_.is_null() {
            return false;
        }
        NodeInfo::possible_maps_are_known((*this).node_info_)
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn HaveMaps(this: *const Self) -> bool {
        if (*this).node_info_.is_null() {
            return false;
        }
        NodeInfo::possible_maps_are_known((*this).node_info_)
    }
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn all_maps_are_fresh(this: *const Self) -> bool {
        Self::HaveMaps(this) && !NodeInfo::maps_are_stale((*this).node_info_)
    }
}

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn all_maps_are_fresh(this: *const Self) -> bool {
        Self::HaveMaps(this) && !NodeInfo::maps_are_stale((*this).node_info_)
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn all_maps_are_fresh(this: *const Self) -> bool {
        Self::HaveMaps(this) && !NodeInfo::maps_are_stale((*this).node_info_)
    }
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn InsertMapChecks(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // We've recorded stale unstable maps. Insert map checks.
        let maps: *const ZoneCompactSet_MapRef = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevGraphBuilder::is_tracing((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevGraphBuilder::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_ce7c8(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    )
                };
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::large!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size(),
            );
            let mut begin_1 = ZoneCompactSet_MapRef::begin(maps);
            let end_1 = ZoneCompactSet_MapRef::end(maps);
            while begin_1.op_ne(end_1) {
                let m: MapRef = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevGraphBuilder::BuildCheckMaps(
                (*this).reducer_,
                (*this).object_,
                VectorOf_SmallZoneVector_MapRef_8_ref(maps_vector).to_Vector_const_MapRef_MapRef(),
                optional_ValueNode_ptr::new(),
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

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn InsertMapChecks(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // We've recorded stale unstable maps. Insert map checks.
        let maps: *const ZoneCompactSet_MapRef = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevReducer_MaglevGraphBuilder::is_tracing((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevReducer_MaglevGraphBuilder::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_ce7c8(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    )
                };
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::large!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size(),
            );
            let mut begin_1 = ZoneCompactSet_MapRef::begin(maps);
            let end_1 = ZoneCompactSet_MapRef::end(maps);
            while begin_1.op_ne(end_1) {
                let m: MapRef = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevReducer_MaglevGraphBuilder::BuildCheckMaps(
                (*this).reducer_,
                (*this).object_,
                VectorOf_SmallZoneVector_MapRef_8_ref(maps_vector).to_Vector_const_MapRef_MapRef(),
                optional_ValueNode_ptr::new_nullopt_t(nullopt),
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
            MaglevReducer_MaglevGraphBuilder::known_node_aspects((*this).reducer_),
            (*this).object_,
        );
        NodeInfo::MarkFresh(mutable_info);
        (*this).node_info_ = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation(MaglevReducer_MaglevGraphBuilder::known_node_aspects(
            (*this).reducer_,
        ));
        ReduceResult::Done()
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn InsertMapChecks(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 {
            return ReduceResult::Done();
        }
        if (*this).node_info_.is_null() {
            return ReduceResult::Done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info_) {
            return ReduceResult::Done();
        }
        // We've recorded stale unstable maps. Insert map checks.
        let maps: *const ZoneCompactSet_MapRef = NodeInfo::possible_maps((*this).node_info_);
        if !(*maps).is_empty() {
            if MaglevReducer_MaglevGraphOptimizer::is_tracing((*this).reducer_) {
                {
                    rt::temp!(t_2, Tracer);
                    rt::large_temp!(t_1, TraceLogger);
                    TraceLogger::ctor(t_1.p(), {
                        MaglevReducer_MaglevGraphOptimizer::tracer(t_2.p(), (*this).reducer_);
                        t_2.live()
                    });
                    TraceLogger::op_shl_PrintNodeLabel(
                        TraceLogger::maglev_op_shl_i8_array_i8_array_ref_118_ce7c8(
                            TraceLogger::op_shl_TraceColor(t_1.live(), trace_color::kInfo),
                            c"  * MapInference emitting map checks for ".as_ptr() as *const [i8; 42],
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object_).base.base),
                    )
                };
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::large!(maps_vector, SmallZoneVector_MapRef_8);
            SmallZoneVector_MapRef_8::ctor(maps_vector, zone);
            SmallVector_MapRef_8_ZoneAllocator_MapRef::reserve(
                maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                (*maps).size(),
            );
            let mut begin_1 = ZoneCompactSet_MapRef::begin(maps);
            let end_1 = ZoneCompactSet_MapRef::end(maps);
            while begin_1.op_ne(end_1) {
                let m: MapRef = begin_1.op_deref();
                SmallVector_MapRef_8_ZoneAllocator_MapRef::push_back(
                    maps_vector as *mut SmallVector_MapRef_8_ZoneAllocator_MapRef,
                    m,
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            if MaglevReducer_MaglevGraphOptimizer::BuildCheckMaps(
                (*this).reducer_,
                (*this).object_,
                VectorOf_SmallZoneVector_MapRef_8_ref(maps_vector).to_Vector_const_MapRef_MapRef(),
                optional_ValueNode_ptr::new_nullopt_t(nullopt),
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
            MaglevReducer_MaglevGraphOptimizer::known_node_aspects((*this).reducer_),
            (*this).object_,
        );
        NodeInfo::MarkFresh(mutable_info);
        (*this).node_info_ = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        KnownNodeAspects::MarkSideEffectsRequireInvalidation(MaglevReducer_MaglevGraphOptimizer::known_node_aspects(
            (*this).reducer_,
        ));
        ReduceResult::Done()
    }
}

impl MapInference_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn TryGetPossibleMaps(this: *const Self) -> optional_ZoneCompactSet_MapRef {
        if (*this).node_info_.is_null() {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if !NodeInfo::possible_maps_are_known((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 && NodeInfo::maps_are_stale((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        optional_ZoneCompactSet_MapRef::new_ZoneCompactSet_MapRef_ref_0(*NodeInfo::possible_maps((*this).node_info_))
    }
}

impl MapInference_MaglevReducer_MaglevGraphBuilder {
    #[inline]
    pub unsafe fn TryGetPossibleMaps(this: *const Self) -> optional_ZoneCompactSet_MapRef {
        if (*this).node_info_.is_null() {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if !NodeInfo::possible_maps_are_known((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 && NodeInfo::maps_are_stale((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        optional_ZoneCompactSet_MapRef::new_ZoneCompactSet_MapRef_ref_0(*NodeInfo::possible_maps((*this).node_info_))
    }
}

impl MapInference_0366 {
    #[inline]
    pub unsafe fn TryGetPossibleMaps(this: *const Self) -> optional_ZoneCompactSet_MapRef {
        if (*this).node_info_.is_null() {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if !NodeInfo::possible_maps_are_known((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        if (*this).variant_ as i32 == Self::kOnlyFresh as i32 && NodeInfo::maps_are_stale((*this).node_info_) {
            return optional_ZoneCompactSet_MapRef::new();
        }
        optional_ZoneCompactSet_MapRef::new_ZoneCompactSet_MapRef_ref_0(*NodeInfo::possible_maps((*this).node_info_))
    }
}
