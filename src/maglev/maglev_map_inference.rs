// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-map-inference.h

use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::base::vector::{ConstVector, vector_of_small_zone_vector};
use crate::src::compiler::heap_refs::MapRef;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::New;
use crate::src::maglev::maglev_known_node_aspects;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_known_node_aspects::NodeInfo;
use crate::src::maglev::maglev_reducer::{
    IsTracing, MaglevReducer, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope, ReduceResult,
    return_if_abort,
};
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger, Tracer};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::SmallZoneVector;

/// This class is a thin wrapper around fetching and using maps known for
/// `object`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference<ReducerT> {
    pub reducer: *mut ReducerT,
    pub object: *mut ValueNode,
    pub node_info: *const NodeInfo,
    pub variant: MapInferenceVariant,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapInferenceVariant {
    /// Use possible_maps only if all are fresh, ie no stale unreliable maps
    /// exist. In this variant, no map checks are needed since we are fully
    /// protected by construction (by previous map checks, and by compilation
    /// dependencies).
    OnlyFresh,
    /// Use all forms of possible_maps. Map checks may have to be emitted.
    All,
}

impl<ReducerT: Copy> MapInference<ReducerT> {
    #[inline]
    pub unsafe fn new(reducer: *mut ReducerT, object: *mut ValueNode) -> Self
    where
        ReducerT: KnownNodeAspects,
    {
        Self::with_variant(
            reducer,
            object,
            if V8_FLAGS.maglev_use_unreliable_maps.to_bool() {
                MapInferenceVariant::All
            } else {
                MapInferenceVariant::OnlyFresh
            },
        )
    }

    #[inline]
    pub unsafe fn with_variant(reducer: *mut ReducerT, object: *mut ValueNode, variant: MapInferenceVariant) -> Self
    where
        ReducerT: KnownNodeAspects,
    {
        Self {
            reducer,
            object,
            node_info: maglev_known_node_aspects::KnownNodeAspects::try_get_info_for(
                <ReducerT as KnownNodeAspects>::known_node_aspects(reducer),
                object,
            ),
            variant,
        }
    }

    #[inline]
    pub unsafe fn have_maps(this: *const Self) -> bool {
        if (*this).node_info.is_null() {
            return false;
        }
        NodeInfo::possible_maps_are_known((*this).node_info)
    }

    #[inline]
    pub unsafe fn all_maps_are_fresh(this: *const Self) -> bool {
        Self::have_maps(this) && !NodeInfo::maps_are_stale((*this).node_info)
    }

    #[inline]
    pub unsafe fn try_get_possible_maps(this: *const Self) -> optional<ZoneCompactSet<MapRef>> {
        if (*this).node_info.is_null() {
            return optional::new();
        }
        if !NodeInfo::possible_maps_are_known((*this).node_info) {
            return optional::new();
        }
        if matches!((*this).variant, MapInferenceVariant::OnlyFresh) && NodeInfo::maps_are_stale((*this).node_info) {
            return optional::new();
        }
        optional::from_v_2(*NodeInfo::possible_maps((*this).node_info))
    }
}

impl MapInference<MaglevGraphBuilder> {
    #[inline]
    pub unsafe fn insert_map_checks(this: *mut Self, zone: *mut Zone) -> ReduceResult {
        if matches!((*this).variant, MapInferenceVariant::OnlyFresh) {
            return ReduceResult::done();
        }
        if (*this).node_info.is_null() {
            return ReduceResult::done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info) {
            return ReduceResult::done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // We've recorded stale unstable maps. Insert map checks.
        let maps = NodeInfo::possible_maps((*this).node_info);
        if !(*maps).is_empty() {
            if MaglevGraphBuilder::is_tracing((*this).reducer) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        MaglevGraphBuilder::tracer(t.p(), (*this).reducer);
                        t.live()
                    });
                    TraceLogger::shl_2::<*const PrintNodeLabel>(
                        TraceLogger::shl_i8::<42>(
                            TraceLogger::shl_2::<TraceColor>(t_2.live(), TraceColor::INFO),
                            rt::literal(b"  * MapInference emitting map checks for \0"),
                        ),
                        &PrintNodeLabel::new(&raw const (*(*this).object).base.base),
                    );
                }
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(SmallZoneVector<MapRef, 8>, maps_vector = SmallZoneVector::<MapRef, 8>::construct::<{ INLINE_SIZE_8 }>(zone));
            SmallVectorZoneAllocator::<MapRef, 8>::reserve(
                maps_vector as *mut SmallVectorZoneAllocator<MapRef, 8>,
                (*maps).size(),
            );
            let mut begin = ZoneCompactSet::<MapRef>::begin(maps);
            let end = ZoneCompactSet::<MapRef>::end(maps);
            while begin.ne(end) {
                let m = begin.deref();
                SmallVectorZoneAllocator::<MapRef, 8>::push_back(
                    maps_vector as *mut SmallVectorZoneAllocator<MapRef, 8>,
                    m,
                );
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            return_if_abort!(MaglevGraphBuilder::build_check_maps(
                (*this).reducer,
                (*this).object,
                vector_of_small_zone_vector::<MapRef, 8>(maps_vector).to_map_ref_vector(),
                optional::<*mut ValueNode>::new_2(),
                false,
                false
            ));
        }
        // Maps are now fresh. Re-fetch via `try_get_mutable_info_for` both to unshare
        // the leaf on write and because `BuildCheckMaps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = maglev_known_node_aspects::KnownNodeAspects::try_get_mutable_info_for(
            MaglevGraphBuilder::known_node_aspects((*this).reducer),
            (*this).object,
        );
        NodeInfo::mark_fresh(mutable_info);
        (*this).node_info = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        maglev_known_node_aspects::KnownNodeAspects::mark_side_effects_require_invalidation(
            MaglevGraphBuilder::known_node_aspects((*this).reducer),
        );
        ReduceResult::done()
    }
}

impl<T: Copy, U: Copy>
    MapInference<MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>>
{
    #[inline]
    pub unsafe fn insert_map_checks(this: *mut Self, zone: *mut Zone) -> ReduceResult
    where
        T: IsTracing + KnownNodeAspects,
        MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
            BuildCheckMaps,
    {
        if matches!((*this).variant, MapInferenceVariant::OnlyFresh) {
            return ReduceResult::done();
        }
        if (*this).node_info.is_null() {
            return ReduceResult::done();
        }
        if !NodeInfo::maps_are_stale((*this).node_info) {
            return ReduceResult::done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // We've recorded stale unstable maps. Insert map checks.
        let maps = NodeInfo::possible_maps((*this).node_info);
        if !(*maps).is_empty() {
            if MaglevReducer::<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>::is_tracing((*this).reducer) {
                {
                    rt::temp!(t, Tracer);
                    rt::temp!(t_2, TraceLogger);
                    TraceLogger::construct(t_2.p(), {
                        MaglevReducer::<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>::tracer(t.p(), (*this).reducer);
                        t.live()
                    });
                    TraceLogger::shl_2::<*const PrintNodeLabel>(TraceLogger::shl_i8::<42>(TraceLogger::shl_2::<TraceColor>(t_2.live(), TraceColor::INFO), rt::literal(b"  * MapInference emitting map checks for \0")), &PrintNodeLabel::new(&raw const (*(*this).object).base.base));
                }
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for BuildCheckMaps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(SmallZoneVector<MapRef, 8>, maps_vector = SmallZoneVector::<MapRef, 8>::construct::<{ INLINE_SIZE_8 }>(zone));
            SmallVectorZoneAllocator::<MapRef, 8>::reserve(
                maps_vector as *mut SmallVectorZoneAllocator<MapRef, 8>,
                (*maps).size(),
            );
            let mut begin = ZoneCompactSet::<MapRef>::begin(maps);
            let end = ZoneCompactSet::<MapRef>::end(maps);
            while begin.ne(end) {
                let m = begin.deref();
                SmallVectorZoneAllocator::<MapRef, 8>::push_back(
                    maps_vector as *mut SmallVectorZoneAllocator<MapRef, 8>,
                    m,
                );
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            return_if_abort!(<MaglevReducer<
                T,
                MaglevReducerLazyDeoptFrameScope<T, U>,
                MaglevReducerEagerDeoptFrameScope<T, U>,
                U,
            > as BuildCheckMaps>::build_check_maps(
                (*this).reducer,
                (*this).object,
                vector_of_small_zone_vector::<MapRef, 8>(maps_vector).to_map_ref_vector(),
                optional::<*mut ValueNode>::from_nullopt_t_nullopt_t(NULLOPT),
                false,
                false
            ));
        }
        // Maps are now fresh. Re-fetch via `try_get_mutable_info_for` both to unshare
        // the leaf on write and because `BuildCheckMaps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = maglev_known_node_aspects::KnownNodeAspects::try_get_mutable_info_for(MaglevReducer::<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>::known_node_aspects((*this).reducer), (*this).object);
        NodeInfo::mark_fresh(mutable_info);
        (*this).node_info = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        maglev_known_node_aspects::KnownNodeAspects::mark_side_effects_require_invalidation(MaglevReducer::<
            T,
            MaglevReducerLazyDeoptFrameScope<T, U>,
            MaglevReducerEagerDeoptFrameScope<T, U>,
            U,
        >::known_node_aspects(
            (*this).reducer
        ));
        ReduceResult::done()
    }
}

impl<ReducerT: Copy> New<*mut ReducerT, *mut ValueNode> for MapInference<ReducerT>
where
    ReducerT: KnownNodeAspects,
{
    #[inline(always)]
    unsafe fn new(reducer: *mut ReducerT, object: *mut ValueNode) -> Self {
        MapInference::<ReducerT>::new(reducer, object)
    }
}

pub trait KnownNodeAspects: Sized {
    unsafe fn known_node_aspects(this: *mut Self) -> *mut maglev_known_node_aspects::KnownNodeAspects;
}

pub trait BuildCheckMaps: Sized {
    unsafe fn build_check_maps(
        this: *mut Self,
        object: *mut ValueNode,
        maps: ConstVector<MapRef>,
        map: optional<*mut ValueNode>,
        has_deprecated_map_without_migration_target: bool,
        migration_done_outside: bool,
    ) -> ReduceResult;
}
