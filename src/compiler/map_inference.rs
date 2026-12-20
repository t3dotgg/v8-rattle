// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/map-inference.cc, src/compiler/map-inference.h

use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::algorithm::{all_of_2, all_of_const_iterator};
use crate::lib::functional::function_3;
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::{InferMapsResult, NodeProperties};
use crate::src::compiler::simplified_operator::{CheckMapsFlag, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::algorithm::any_of_const_iterator;
use crate::src::objects::instance_type::{InstanceType, is_js_receiver, is_string};
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};

/// The MapInference class provides access to the "inferred" maps of an
/// {object}. This information can be either "reliable", meaning that the object
/// is guaranteed to have one of these maps at runtime, or "unreliable", meaning
/// that the object is guaranteed to have HAD one of these maps.
///
/// The MapInference class does not expose whether or not the information is
/// reliable. A client is expected to eventually make the information reliable by
/// calling one of several methods that will either insert map checks, or record
/// stability dependencies (or do nothing if the information was already
/// reliable).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference {
    pub broker: *mut JSHeapBroker,
    pub object: *mut Node,
    pub maps: ZoneCompactSet<MapRef>,
    pub maps_state: MapInferenceEnum,
}

pub type MapInferenceEnum = u32;
impl MapInference {
    pub const RELIABLE_OR_GUARDED: MapInferenceEnum = 0;
    pub const UNRELIABLE_DONT_NEED_GUARD: MapInferenceEnum = 1;
    pub const UNRELIABLE_NEED_GUARD: MapInferenceEnum = 2;
}

impl rt::Destroy for MapInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInference) { MapInference::destroy(this) }
}

impl MapInference {
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, object: *mut Node, effect: Effect) {
        (*this).broker = broker;
        (*this).object = object;
        (*this).maps = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe((*this).broker, (*this).object, effect, &raw mut (*this).maps);
        (*this).maps_state = if matches!(result, InferMapsResult::UnreliableMaps) {
            Self::UNRELIABLE_DONT_NEED_GUARD
        } else {
            Self::RELIABLE_OR_GUARDED
        };
    }

    /// The destructor checks that the information has been made reliable (if
    /// necessary) and force-crashes if not.
    pub unsafe fn destroy(this: *mut Self) {
        check!(Self::safe(this), c"Safe()");
    }

    pub unsafe fn safe(this: *const Self) -> bool { (*this).maps_state != Self::UNRELIABLE_NEED_GUARD }

    pub unsafe fn set_need_guard_if_unreliable(this: *mut Self) {
        check!(Self::have_maps(this), c"HaveMaps()");
        if (*this).maps_state == Self::UNRELIABLE_DONT_NEED_GUARD {
            (*this).maps_state = Self::UNRELIABLE_NEED_GUARD;
        }
    }

    pub unsafe fn set_guarded(this: *mut Self) { (*this).maps_state = Self::RELIABLE_OR_GUARDED; }

    /// Is there any information at all?
    pub unsafe fn have_maps(this: *const Self) -> bool { !(*this).maps.is_empty() }

    /// These queries don't require a guard.
    ///
    pub unsafe fn all_of_instance_types_are_js_receiver(this: *const Self) -> bool {
        rt::temp!(t, function_3<InstanceType>);
        <function_3<InstanceType>>::construct(t.p(), Some(is_js_receiver));
        Self::all_of_instance_types_unsafe(this, t.live())
    }

    /// Here, {type} must not be a String type.
    pub unsafe fn all_of_instance_types_are(this: *const Self, type_: InstanceType) -> bool {
        check!(!is_string(type_), c"!InstanceTypeChecker::IsString(type)");
        {
            rt::temp!(t, function_3<InstanceType>);
            <function_3<InstanceType>>::construct_2::<MapInferenceAllOfInstanceTypesAreClosure>(
                t.p(),
                MapInferenceAllOfInstanceTypesAreClosure { type_ },
            );
            Self::all_of_instance_types_unsafe(this, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInferenceAllOfInstanceTypesAreClosure {
    pub type_: InstanceType,
}

impl MapInferenceAllOfInstanceTypesAreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, other: InstanceType) -> bool { (*this).type_ == other }
}

impl Call<InstanceType, bool, 0, (), 0> for MapInferenceAllOfInstanceTypesAreClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, other: InstanceType) -> bool {
        MapInferenceAllOfInstanceTypesAreClosure::call(this, other)
    }
}

impl MapInference {
    pub unsafe fn any_of_instance_types_are(this: *const Self, type_: InstanceType) -> bool {
        check!(!is_string(type_), c"!InstanceTypeChecker::IsString(type)");
        {
            rt::temp!(t, function_3<InstanceType>);
            <function_3<InstanceType>>::construct_2::<AnyOfInstanceTypesAreClosure>(
                t.p(),
                AnyOfInstanceTypesAreClosure { type_ },
            );
            Self::any_of_instance_types_unsafe(this, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfInstanceTypesAreClosure {
    pub type_: InstanceType,
}

impl AnyOfInstanceTypesAreClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, other: InstanceType) -> bool { (*this).type_ == other }
}

impl Call<InstanceType, bool, 0, (), 0> for AnyOfInstanceTypesAreClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, other: InstanceType) -> bool { AnyOfInstanceTypesAreClosure::call(this, other) }
}

impl MapInference {
    pub unsafe fn all_of_instance_types(this: *mut Self, f: *mut function_3<InstanceType>) -> bool {
        Self::set_need_guard_if_unreliable(this);
        Self::all_of_instance_types_unsafe(this, &mut rt::scoped(<function_3<InstanceType>>::new_copy(f)).0)
    }

    pub unsafe fn all_of_instance_types_unsafe(this: *const Self, f: *mut function_3<InstanceType>) -> bool {
        check!(Self::have_maps(this), c"HaveMaps()");
        rt::scoped!(
            MapInferenceAllOfInstanceTypesUnsafeClosure,
            instance_type = MapInferenceAllOfInstanceTypesUnsafeClosure { f: <function_3<InstanceType>>::new_copy(f) }
        );
        all_of_const_iterator::<MapInferenceAllOfInstanceTypesUnsafeClosure>(
            ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps),
            ZoneCompactSet::<MapRef>::end(&raw const (*this).maps),
            &mut rt::scoped(MapInferenceAllOfInstanceTypesUnsafeClosure::new_copy(&raw const instance_type)).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInferenceAllOfInstanceTypesUnsafeClosure {
    pub f: function_3<InstanceType>,
}

impl MapInferenceAllOfInstanceTypesUnsafeClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { f: <function_3<InstanceType>>::new_copy(&raw const (*p1).f) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        <function_3<InstanceType>>::call(&raw const (*this).f, MapRef::instance_type(&raw const map))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <function_3<InstanceType>>::destroy(&raw mut (*this).f); }
}

impl rt::Destroy for MapInferenceAllOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInferenceAllOfInstanceTypesUnsafeClosure) {
        MapInferenceAllOfInstanceTypesUnsafeClosure::destroy(this)
    }
}

impl Call<MapRef, bool, 0, (), 0> for MapInferenceAllOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool {
        MapInferenceAllOfInstanceTypesUnsafeClosure::call(this, map)
    }
}

impl MapInference {
    pub unsafe fn any_of_instance_types_unsafe(this: *const Self, f: *mut function_3<InstanceType>) -> bool {
        check!(Self::have_maps(this), c"HaveMaps()");
        rt::scoped!(
            AnyOfInstanceTypesUnsafeClosure,
            instance_type = AnyOfInstanceTypesUnsafeClosure { f: <function_3<InstanceType>>::new_copy(f) }
        );
        any_of_const_iterator(
            ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps),
            ZoneCompactSet::<MapRef>::end(&raw const (*this).maps),
            &mut rt::scoped(AnyOfInstanceTypesUnsafeClosure::new_copy(&raw const instance_type)).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfInstanceTypesUnsafeClosure {
    pub f: function_3<InstanceType>,
}

impl AnyOfInstanceTypesUnsafeClosure {
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { f: <function_3<InstanceType>>::new_copy(&raw const (*p1).f) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        <function_3<InstanceType>>::call(&raw const (*this).f, MapRef::instance_type(&raw const map))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <function_3<InstanceType>>::destroy(&raw mut (*this).f); }
}

impl rt::Destroy for AnyOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyOfInstanceTypesUnsafeClosure) { AnyOfInstanceTypesUnsafeClosure::destroy(this) }
}

impl Call<MapRef, bool, 0, (), 0> for AnyOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { AnyOfInstanceTypesUnsafeClosure::call(this, map) }
}

impl MapInference {
    /// These queries require a guard. (Even instance types are generally not
    /// reliable because of how the representation of a string can change.)
    pub unsafe fn get_maps(this: *mut Self) -> *const ZoneCompactSet<MapRef> {
        Self::set_need_guard_if_unreliable(this);
        &raw const (*this).maps
    }

    pub unsafe fn is(this: *mut Self, expected_map: MapRef) -> bool {
        if !Self::have_maps(this) {
            return false;
        }
        if (*this).maps.size() != 1 {
            return false;
        }
        ObjectRef::equals(&mut (*this).maps.at(0) as *mut MapRef as *const ObjectRef, expected_map.base.base)
    }

    /// Inserts map checks even if maps were already reliable.
    pub unsafe fn insert_map_checks(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) {
        check!(Self::have_maps(this), c"HaveMaps()");
        check!((*feedback).is_valid(), c"feedback.IsValid()");
        Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                MachineGraph::graph(jsgraph as *const MachineGraph),
                SimplifiedOperatorBuilder::check_maps(
                    JSGraph::simplified(jsgraph),
                    <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None),
                    (*this).maps,
                    feedback,
                ),
                (*this).object,
                *effect,
                control,
            ),
        );
        Self::set_guarded(this);
    }

    /// These methods provide a guard.
    ///
    /// Returns true iff maps were already reliable or stability dependencies were
    /// successfully recorded.
    pub unsafe fn rely_on_maps_via_stability(this: *mut Self, dependencies: *mut CompilationDependencies) -> bool {
        check!(Self::have_maps(this), c"HaveMaps()");
        Self::rely_on_maps_helper(
            this,
            dependencies,
            std::ptr::null_mut::<JSGraph>(),
            std::ptr::null_mut::<Effect>(),
            Control::new(std::ptr::null_mut::<Node>()),
            &FeedbackSource::new(),
        )
    }

    /// Records stability dependencies if possible, otherwise it inserts map
    /// checks. Does nothing if maps were already reliable. Returns true iff
    /// dependencies were taken.
    pub unsafe fn rely_on_maps_prefer_stability(
        this: *mut Self,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) -> bool {
        check!(Self::have_maps(this), c"HaveMaps()");
        if Self::safe(this) {
            return false;
        }
        if Self::rely_on_maps_via_stability(this, dependencies) {
            return true;
        }
        check!(
            Self::rely_on_maps_helper(
                this,
                std::ptr::null_mut::<CompilationDependencies>(),
                jsgraph,
                effect,
                control,
                feedback
            ),
            c"RelyOnMapsHelper(nullptr, jsgraph, effect, control, feedback)"
        );
        false
    }

    pub unsafe fn rely_on_maps_helper(
        this: *mut Self,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) -> bool {
        if Self::safe(this) {
            return true;
        }
        let is_stable = RelyOnMapsHelperClosure { _empty: 0 };
        if !dependencies.is_null()
            && all_of_2::<ZoneCompactSetConstIterator, RelyOnMapsHelperClosure>(
                ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps),
                ZoneCompactSet::<MapRef>::end(&raw const (*this).maps),
                is_stable,
            )
        {
            let mut begin = ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps);
            let end = ZoneCompactSet::<MapRef>::end(&raw const (*this).maps);
            while begin.ne(end) {
                let map = begin.deref();
                CompilationDependencies::depend_on_stable_map(dependencies, map);
                ZoneCompactSetConstIterator::inc(&raw mut begin);
            }
            Self::set_guarded(this);
            true
        } else if (*feedback).is_valid() {
            Self::insert_map_checks(this, jsgraph, effect, control, feedback);
            true
        } else {
            false
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelyOnMapsHelperClosure {
    pub _empty: u8,
}

impl RelyOnMapsHelperClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::is_stable(&raw const map) }
}

impl Call<MapRef, bool, 0, (), 0> for RelyOnMapsHelperClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { RelyOnMapsHelperClosure::call(this, map) }
}

impl MapInference {
    /// Internally marks the maps as reliable (thus bypassing the safety check) and
    /// returns the no_change reduction. USE THIS ONLY WHEN RETURNING, e.g.:
    ///   if (foo) return inference.no_change();
    pub unsafe fn no_change(this: *mut Self) -> Reduction {
        Self::set_guarded(this);
        ZoneCompactSet::<MapRef>::clear(&raw mut (*this).maps); // Just to make some CHECKs fail if {this} gets used after.
        Reducer::no_change()
    }
}
