// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-map-inference.h

use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::src::base::macros::Use;
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::vector::vector_of;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::copies::base::small_vector::INLINE_SIZE_8;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::maglev::maglev_known_node_aspects;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_graph_labeller::PrintNodeLabel;
use crate::src::maglev::maglev_ir::{
    Abort, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeIntPtrToFloat64, ChangeUint32ToFloat64,
    CheckMaglevType, CheckMaps, CheckMapsWithAlreadyLoadedMap, CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt,
    CheckedFloat64ToInt32, CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32, CheckedIntPtrToInt32,
    CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedSmiUntag, CheckedUint32ToInt32, Deopt, Float64ToTagged, HoleyFloat64ToTagged,
    Int32ToNumber, IntPtrToNumber, Trap, TruncateUint32ToInt32, Uint32ToNumber, UnsafeFloat64ToHoleyFloat64,
    UnsafeHoleyFloat64ToFloat64, UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64,
    UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64, UnsafeSmiTagInt32, UnsafeSmiTagIntPtr,
    UnsafeSmiTagUint32, UnsafeSmiUntag, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::NodeInfo;
use crate::src::maglev::maglev_node_type::static_type_for_map;
use crate::src::maglev::maglev_reducer::{
    AttachExtraInfoAndAddToGraph, EmitAbruptBlockEnd, MaglevReducer, MaglevReducerEagerDeoptFrameScope,
    MaglevReducerLazyDeoptFrameScope, MaglevReducerMaglevGraphBuilder, MaglevReducerMaglevGraphOptimizer, ReduceResult,
    return_if_abort,
};
use crate::src::maglev::maglev_tracer::{TraceColor, TraceLogger};
use crate::src::objects::js_objects::JSObject;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::SmallZoneVector;
use rt::{Place as _, Ptr, Text as _};

/// This class is a thin wrapper around fetching and using maps known for
/// `object`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference<ReducerT> {
    pub reducer: Ptr<ReducerT>,
    pub object: Ptr<ValueNode>,
    pub node_info: Ptr<NodeInfo>,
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
    pub unsafe fn new(reducer: Ptr<ReducerT>, object: Ptr<ValueNode>) -> Self
    where
        Self: New<ReducerT>,
    {
        <Self as New<ReducerT>>::new(
            reducer,
            object,
            if V8_FLAGS.maglev_use_unreliable_maps.to_value() {
                MapInferenceVariant::All
            } else {
                MapInferenceVariant::OnlyFresh
            },
        )
    }

    #[inline]
    pub unsafe fn have_maps(&self) -> bool {
        if self.node_info.is_null() {
            return false;
        }
        self.node_info.possible_maps_are_known()
    }

    #[inline]
    pub unsafe fn all_maps_are_fresh(&self) -> bool { self.have_maps() && !self.node_info.maps_are_stale() }

    #[inline]
    pub unsafe fn try_get_possible_maps(&self) -> optional_3<ZoneCompactSet<MapRef>> {
        if self.node_info.is_null() {
            return optional_3::new();
        }
        if !self.node_info.possible_maps_are_known() {
            return optional_3::new();
        }
        if matches!(self.variant, MapInferenceVariant::OnlyFresh) && self.node_info.maps_are_stale() {
            return optional_3::new();
        }
        optional_3::from_value_2(*self.node_info.possible_maps())
    }
}

impl MapInference<MaglevGraphBuilder> {
    #[inline]
    pub unsafe fn with_variant(
        reducer: Ptr<MaglevGraphBuilder>,
        object: Ptr<ValueNode>,
        variant: MapInferenceVariant,
    ) -> Self {
        let this = Self { reducer, object, node_info: reducer.known_node_aspects().try_get_info_for(object), variant };
        if !this.have_maps() {
            this.record_stable_map_of_constant();
        }
        this
    }

    #[inline]
    pub unsafe fn insert_map_checks(&self, zone: Ptr<Zone>) -> ReduceResult {
        if matches!(self.variant, MapInferenceVariant::OnlyFresh) {
            // DCHECK(all_maps_are_fresh());
            return ReduceResult::done();
        }
        if self.node_info.is_null() {
            return ReduceResult::done();
        }
        if !self.node_info.maps_are_stale() {
            return ReduceResult::done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // DCHECK(node_info->any_map_is_unstable());
        // We've recorded stale unstable maps. Insert map checks.
        let maps = self.node_info.possible_maps();
        if !maps.is_empty() {
            if self.reducer.is_tracing() {
                rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
                t.shl_2(TraceColor::INFO)
                    .shl_i8::<42>(Ptr::new(rt::literal(b"  * MapInference emitting map checks for \0")))
                    .shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(self.object.base.base.p())));
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for build_check_maps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(SmallZoneVector<MapRef, 8>, maps_vector = SmallZoneVector::<MapRef, 8>::construct::<{ INLINE_SIZE_8 }>(zone));
            maps_vector.reserve(maps.size());
            let begin = maps.begin();
            let end = maps.end();
            while begin.ne(end) {
                let m = begin.deref();
                maps_vector.push_back(m);
                begin.inc();
            }
            return_if_abort!(self.reducer.build_check_maps(
                self.object,
                vector_of(maps_vector).to_vector(),
                optional_2::new(),
                false,
                false
            ));
        }
        // Maps are now fresh. Re-fetch via `try_get_mutable_info_for` both to unshare
        // the leaf on write and because `build_check_maps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = self.reducer.known_node_aspects().try_get_mutable_info_for(self.object);
        // DCHECK_NOT_NULL(mutable_info);
        mutable_info.mark_fresh();
        self.m().node_info = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        self.reducer.known_node_aspects().mark_side_effects_require_invalidation();
        ReduceResult::done()
    }

    /// Constants whose map is stable don't need map checks, and so nobody has
    /// recorded their map.
    #[inline]
    pub unsafe fn record_stable_map_of_constant(&self) {
        let constant = self.reducer.try_get_constant::<JSObject, _>(self.object, Ptr::null());
        if !constant.has_value() {
            return;
        }
        let broker = self.reducer.broker();
        // The runtime has to see all changes of these two prototypes.
        if Ptr::to(&mut constant.arrow()).arrow().is_array_or_object_prototype(broker) {
            return;
        }
        let map = Ptr::to(&mut constant.arrow()).arrow().map(broker);
        if !map.is_stable() {
            return;
        }
        broker.dependencies().depend_on_stable_map(map);
        let node_info = self.reducer.known_node_aspects().get_or_create_info_for(broker, self.object);
        {
            // any_map_is_unstable=
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new(Ptr::to(&mut node_info.set_possible_maps(
                Ptr::to(&mut ZoneCompactSet::<MapRef>::with_handle(map)),
                false,
                static_type_for_map(map, broker),
                broker,
                self.reducer.known_node_aspects(),
            )))];
        }
        self.m().node_info = node_info;
    }
}

impl<T: Copy, U: Copy>
    MapInference<MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>>
{
    #[inline]
    pub unsafe fn with_variant(
        reducer: Ptr<
            MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>,
        >,
        object: Ptr<ValueNode>,
        variant: MapInferenceVariant,
    ) -> Self
    where
        MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
            KnownNodeAspects,
        Self: RecordStableMapOfConstant,
    {
        let this = Self {
            reducer,
            object,
            node_info: <MaglevReducer<
                T,
                MaglevReducerLazyDeoptFrameScope<T, U>,
                MaglevReducerEagerDeoptFrameScope<T, U>,
                U,
            > as KnownNodeAspects>::known_node_aspects(&reducer)
            .try_get_info_for(object),
            variant,
        };
        if !this.have_maps() {
            <Self as RecordStableMapOfConstant>::record_stable_map_of_constant(&this);
        }
        this
    }

    #[inline]
    pub unsafe fn insert_map_checks(&self, zone: Ptr<Zone>) -> ReduceResult
    where
        MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
            IsTracing
                + KnownNodeAspects
                + EmitAbruptBlockEnd<DeoptimizeReason, Deopt, Ptr<DeoptimizeReason>>
                + AttachExtraInfoAndAddToGraph<Trap>
                + AttachExtraInfoAndAddToGraph<CheckMaglevType>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiTagInt32>
                + AttachExtraInfoAndAddToGraph<Int32ToNumber>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiTagUint32>
                + AttachExtraInfoAndAddToGraph<Uint32ToNumber>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiTagFloat64>
                + AttachExtraInfoAndAddToGraph<Float64ToTagged>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiTagHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<HoleyFloat64ToTagged>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiTagIntPtr>
                + AttachExtraInfoAndAddToGraph<IntPtrToNumber>
                + AttachExtraInfoAndAddToGraph<CheckedNumberToInt32>
                + AttachExtraInfoAndAddToGraph<UnsafeSmiUntag>
                + AttachExtraInfoAndAddToGraph<CheckedSmiUntag>
                + AttachExtraInfoAndAddToGraph<TruncateUint32ToInt32>
                + AttachExtraInfoAndAddToGraph<CheckedUint32ToInt32>
                + AttachExtraInfoAndAddToGraph<CheckedFloat64ToInt32>
                + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToInt32>
                + AttachExtraInfoAndAddToGraph<CheckedIntPtrToInt32>
                + AttachExtraInfoAndAddToGraph<CheckedNumberToFloat64>
                + AttachExtraInfoAndAddToGraph<UnsafeNumberToFloat64>
                + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToFloat64>
                + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToFloat64>
                + AttachExtraInfoAndAddToGraph<ChangeInt32ToFloat64>
                + AttachExtraInfoAndAddToGraph<ChangeUint32ToFloat64>
                + AttachExtraInfoAndAddToGraph<ChangeIntPtrToFloat64>
                + AttachExtraInfoAndAddToGraph<CheckedHoleyFloat64ToFloat64>
                + AttachExtraInfoAndAddToGraph<UnsafeHoleyFloat64ToFloat64>
                + AttachExtraInfoAndAddToGraph<UnsafeNumberOrOddballToHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<CheckedNumberOrOddballToHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<ChangeFloat64ToHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<UnsafeFloat64ToHoleyFloat64>
                + AttachExtraInfoAndAddToGraph<CheckMapsWithMigration>
                + AttachExtraInfoAndAddToGraph<CheckMapsWithMigrationAndDeopt>
                + AttachExtraInfoAndAddToGraph<CheckMapsWithAlreadyLoadedMap>
                + AttachExtraInfoAndAddToGraph<CheckMaps>
                + EmitAbruptBlockEnd<AbortReason, Abort, Ptr<AbortReason>>,
    {
        if matches!(self.variant, MapInferenceVariant::OnlyFresh) {
            // DCHECK(all_maps_are_fresh());
            return ReduceResult::done();
        }
        if self.node_info.is_null() {
            return ReduceResult::done();
        }
        if !self.node_info.maps_are_stale() {
            return ReduceResult::done();
        }
        // maps_are_stale implies the presence of unstable maps.
        // DCHECK(node_info->any_map_is_unstable());
        // We've recorded stale unstable maps. Insert map checks.
        let maps = self.node_info.possible_maps();
        if !maps.is_empty() {
            if <MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U> as IsTracing>::is_tracing(&self.reducer) {
                rt::object!(t = TraceLogger::construct(self.reducer.tracer()));
                t.shl_2(TraceColor::INFO).shl_i8::<42>(Ptr::new(rt::literal(b"  * MapInference emitting map checks for \0"))).shl_2::<Ptr<PrintNodeLabel>>(Ptr::to(&mut PrintNodeLabel::new(self.object.base.base.p())));
            }
            // `maps` uses linear storage, but unfortunately we cannot exploit that
            // easily for build_check_maps since it stores ObjectData underneath, which
            // needs to be converted to MapRefs first.
            rt::local!(SmallZoneVector<MapRef, 8>, maps_vector = SmallZoneVector::<MapRef, 8>::construct::<{ INLINE_SIZE_8 }>(zone));
            maps_vector.reserve(maps.size());
            let begin = maps.begin();
            let end = maps.end();
            while begin.ne(end) {
                let m = begin.deref();
                maps_vector.push_back(m);
                begin.inc();
            }
            return_if_abort!(self.reducer.build_check_maps(
                self.object,
                vector_of(maps_vector).to_vector(),
                optional_2::from_nullopt_t(NULLOPT),
                false,
                false
            ));
        }
        // Maps are now fresh. Re-fetch via `try_get_mutable_info_for` both to unshare
        // the leaf on write and because `build_check_maps` may have cloned or mutated
        // `known_node_aspects()`.
        let mutable_info = <MaglevReducer<
            T,
            MaglevReducerLazyDeoptFrameScope<T, U>,
            MaglevReducerEagerDeoptFrameScope<T, U>,
            U,
        > as KnownNodeAspects>::known_node_aspects(&self.reducer)
        .try_get_mutable_info_for(self.object);
        // DCHECK_NOT_NULL(mutable_info);
        mutable_info.mark_fresh();
        self.m().node_info = mutable_info;
        // We have unstable maps and must re-enable invalidation tracking.
        <MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U> as KnownNodeAspects>::known_node_aspects(&self.reducer).mark_side_effects_require_invalidation();
        ReduceResult::done()
    }
}

impl MapInference<MaglevReducerMaglevGraphBuilder> {
    #[inline]
    pub unsafe fn record_stable_map_of_constant(&self) {
        let constant = self.reducer.try_get_constant::<JSObject, _>(self.object, Ptr::null());
        if !constant.has_value() {
            return;
        }
        let broker = self.reducer.broker();
        // The runtime has to see all changes of these two prototypes.
        if Ptr::to(&mut constant.arrow()).arrow().is_array_or_object_prototype(broker) {
            return;
        }
        let map = Ptr::to(&mut constant.arrow()).arrow().map(broker);
        if !map.is_stable() {
            return;
        }
        broker.dependencies().depend_on_stable_map(map);
        let node_info = self.reducer.known_node_aspects().get_or_create_info_for(broker, self.object);
        {
            // any_map_is_unstable=
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new(Ptr::to(&mut node_info.set_possible_maps(
                Ptr::to(&mut ZoneCompactSet::<MapRef>::with_handle(map)),
                false,
                static_type_for_map(map, broker),
                broker,
                self.reducer.known_node_aspects(),
            )))];
        }
        self.m().node_info = node_info;
    }
}

impl MapInference<MaglevReducerMaglevGraphOptimizer> {
    #[inline]
    pub unsafe fn record_stable_map_of_constant(&self) {
        let constant = self.reducer.try_get_constant::<JSObject, _>(self.object, Ptr::null());
        if !constant.has_value() {
            return;
        }
        let broker = self.reducer.broker();
        // The runtime has to see all changes of these two prototypes.
        if Ptr::to(&mut constant.arrow()).arrow().is_array_or_object_prototype(broker) {
            return;
        }
        let map = Ptr::to(&mut constant.arrow()).arrow().map(broker);
        if !map.is_stable() {
            return;
        }
        broker.dependencies().depend_on_stable_map(map);
        let node_info = self.reducer.known_node_aspects().get_or_create_info_for(broker, self.object);
        {
            // any_map_is_unstable=
            let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new(Ptr::to(&mut node_info.set_possible_maps(
                Ptr::to(&mut ZoneCompactSet::<MapRef>::with_handle(map)),
                false,
                static_type_for_map(map, broker),
                broker,
                self.reducer.known_node_aspects(),
            )))];
        }
        self.m().node_info = node_info;
    }
}

pub trait New<ReducerT>: Sized {
    unsafe fn new(reducer: Ptr<ReducerT>, object: Ptr<ValueNode>, variant: MapInferenceVariant) -> Self;
}

impl<ReducerT: Copy> NewWithObject<Ptr<ReducerT>, Ptr<ValueNode>> for MapInference<ReducerT>
where
    Self: New<ReducerT>,
{
    #[inline(always)]
    unsafe fn new(reducer: Ptr<ReducerT>, object: Ptr<ValueNode>) -> Self {
        MapInference::<ReducerT>::new(reducer, object)
    }
}

pub trait RecordStableMapOfConstant: Sized {
    unsafe fn record_stable_map_of_constant(&self);
}

pub trait KnownNodeAspects: Sized {
    unsafe fn known_node_aspects(&self) -> Ptr<maglev_known_node_aspects::KnownNodeAspects>;
}

rt::forward!(MapInference<MaglevGraphBuilder> as New<MaglevGraphBuilder>: new(reducer: Ptr<MaglevGraphBuilder>, object: Ptr<ValueNode>, variant: MapInferenceVariant) -> Self = Self::with_variant);

impl<T: Copy, U: Copy>
    New<MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>>
    for MapInference<
        MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>,
    >
where
    MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>:
        KnownNodeAspects,
    Self: RecordStableMapOfConstant,
{
    #[inline(always)]
    unsafe fn new(
        reducer: Ptr<
            MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>,
        >,
        object: Ptr<ValueNode>,
        variant: MapInferenceVariant,
    ) -> Self {
        MapInference::<
            MaglevReducer<T, MaglevReducerLazyDeoptFrameScope<T, U>, MaglevReducerEagerDeoptFrameScope<T, U>, U>,
        >::with_variant(reducer, object, variant)
    }
}

pub trait IsTracing: Sized {
    unsafe fn is_tracing(&self) -> bool;
}

rt::forward!(MapInference<MaglevReducerMaglevGraphBuilder> as RecordStableMapOfConstant: record_stable_map_of_constant(&self) = Self::record_stable_map_of_constant);
rt::forward!(MapInference<MaglevReducerMaglevGraphOptimizer> as RecordStableMapOfConstant: record_stable_map_of_constant(&self) = Self::record_stable_map_of_constant);
