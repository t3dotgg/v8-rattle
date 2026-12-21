// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/map-inference.cc, src/compiler/map-inference.h

use crate::lib::algorithm::{all_of_3, all_of_all_of_instance_types_unsafe_closure};
use crate::lib::functional::function_2;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::logging::check;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraitsMapRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::{InferMapsResult, NodeProperties};
use crate::src::compiler::simplified_operator::CheckMapsFlag;
use crate::src::copies::lib::algorithm::any_of_const_iterator;
use crate::src::objects::instance_type::{InstanceType, is_js_receiver, is_string};
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use rt::{Place as _, Ptr, Text as _};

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
    pub broker: Ptr<JSHeapBroker>,
    pub object: Ptr<Node>,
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
    unsafe fn destroy(this: *mut MapInference) { MapInference::destroy(&*this) }
}

impl MapInference {
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>, object: Ptr<Node>, effect: Effect) {
        self.m().broker = broker;
        self.m().object = object;
        self.m().maps = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::infer_maps_unsafe(self.broker, self.object, effect, self.maps.p());
        self.m().maps_state = if matches!(result, InferMapsResult::UnreliableMaps) {
            Self::UNRELIABLE_DONT_NEED_GUARD
        } else {
            Self::RELIABLE_OR_GUARDED
        };
        // DCHECK_EQ(maps.is_empty(), result == NodeProperties::NoMaps);
    }

    /// The destructor checks that the information has been made reliable (if
    /// necessary) and force-crashes if not.
    pub unsafe fn destroy(&self) {
        check!(self.safe(), c"Safe()");
    }

    pub unsafe fn safe(&self) -> bool { self.maps_state != Self::UNRELIABLE_NEED_GUARD }

    pub unsafe fn set_need_guard_if_unreliable(&self) {
        check!(self.have_maps(), c"HaveMaps()");
        if self.maps_state == Self::UNRELIABLE_DONT_NEED_GUARD {
            self.m().maps_state = Self::UNRELIABLE_NEED_GUARD;
        }
    }

    pub unsafe fn set_guarded(&self) { self.m().maps_state = Self::RELIABLE_OR_GUARDED; }

    /// Is there any information at all?
    pub unsafe fn have_maps(&self) -> bool { !self.maps.is_empty() }

    /// These queries don't require a guard.
    pub unsafe fn all_of_instance_types_are_js_receiver(&self) -> bool {
        rt::object!(function_2<InstanceType>, t = <function_2<InstanceType>>::construct(Some(is_js_receiver)));
        self.all_of_instance_types_unsafe(t)
    }

    /// Here, {type} must not be a String type.
    pub unsafe fn all_of_instance_types_are(&self, type_: InstanceType) -> bool {
        check!(!is_string(type_), c"!InstanceTypeChecker::IsString(type)");
        self.all_of_instance_types_unsafe(Ptr::to(
            &mut rt::scoped::<function_2<InstanceType>>(rt::function!(move |other: InstanceType| type_ == other)).0,
        ))
    }

    pub unsafe fn any_of_instance_types_are(&self, type_: InstanceType) -> bool {
        check!(!is_string(type_), c"!InstanceTypeChecker::IsString(type)");
        self.any_of_instance_types_unsafe(Ptr::to(
            &mut rt::scoped::<function_2<InstanceType>>(rt::function!(move |other: InstanceType| type_ == other)).0,
        ))
    }

    pub unsafe fn all_of_instance_types(&self, f: Ptr<function_2<InstanceType>>) -> bool {
        self.set_need_guard_if_unreliable();
        self.all_of_instance_types_unsafe(Ptr::to(&mut rt::scoped(function_2::new_copy(f)).0))
    }

    pub unsafe fn all_of_instance_types_unsafe(&self, f: Ptr<function_2<InstanceType>>) -> bool {
        check!(self.have_maps(), c"HaveMaps()");
        rt::scoped!(
            MapInferenceAllOfInstanceTypesUnsafeClosure,
            instance_type = MapInferenceAllOfInstanceTypesUnsafeClosure { f: function_2::new_copy(f) }
        );
        all_of_all_of_instance_types_unsafe_closure(
            self.maps.begin(),
            self.maps.end(),
            Ptr::to(&mut rt::scoped(MapInferenceAllOfInstanceTypesUnsafeClosure::new_copy(instance_type.p())).0),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInferenceAllOfInstanceTypesUnsafeClosure {
    pub f: function_2<InstanceType>,
}

impl MapInferenceAllOfInstanceTypesUnsafeClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { f: function_2::new_copy(other.f.p()) } }

    #[inline]
    pub unsafe fn call(&self, map: MapRef) -> bool { self.f.call_3(map.instance_type()) }

    #[inline]
    pub unsafe fn destroy(&self) { self.f.destroy(); }
}

impl rt::Destroy for MapInferenceAllOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInferenceAllOfInstanceTypesUnsafeClosure) {
        MapInferenceAllOfInstanceTypesUnsafeClosure::destroy(&*this)
    }
}

impl MapInference {
    pub unsafe fn any_of_instance_types_unsafe(&self, f: Ptr<function_2<InstanceType>>) -> bool {
        check!(self.have_maps(), c"HaveMaps()");
        rt::scoped!(
            AnyOfInstanceTypesUnsafeClosure,
            instance_type = AnyOfInstanceTypesUnsafeClosure { f: function_2::new_copy(f) }
        );
        any_of_const_iterator(
            self.maps.begin(),
            self.maps.end(),
            Ptr::to(&mut rt::scoped(AnyOfInstanceTypesUnsafeClosure::new_copy(instance_type.p())).0),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfInstanceTypesUnsafeClosure {
    pub f: function_2<InstanceType>,
}

impl AnyOfInstanceTypesUnsafeClosure {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { f: function_2::new_copy(other.f.p()) } }

    #[inline]
    pub unsafe fn call(&self, map: MapRef) -> bool { self.f.call_3(map.instance_type()) }

    #[inline]
    pub unsafe fn destroy(&self) { self.f.destroy(); }
}

impl rt::Destroy for AnyOfInstanceTypesUnsafeClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyOfInstanceTypesUnsafeClosure) { AnyOfInstanceTypesUnsafeClosure::destroy(&*this) }
}

impl MapInference {
    /// These queries require a guard. (Even instance types are generally not
    /// reliable because of how the representation of a string can change.)
    pub unsafe fn get_maps(&self) -> Ptr<ZoneCompactSet<MapRef>> {
        self.set_need_guard_if_unreliable();
        self.maps.p()
    }

    pub unsafe fn is(&self, expected_map: MapRef) -> bool {
        if !self.have_maps() {
            return false;
        }
        if self.maps.size() != 1 {
            return false;
        }
        Ptr::to(&mut self.maps.at::<ZoneCompactSetTraitsMapRef, ObjectData>(0)).equals(expected_map.base.base)
    }

    /// Inserts map checks even if maps were already reliable. With another
    /// {object}, the checks are for that one.
    pub unsafe fn insert_map_checks(
        &self,
        jsgraph: Ptr<JSGraph>,
        effect: Ptr<Effect>,
        control: Control,
        feedback: Ptr<FeedbackSource>,
        object: Ptr<Node>,
    ) {
        check!(self.have_maps(), c"HaveMaps()");
        check!(feedback.is_valid(), c"feedback.IsValid()");
        effect.assign(jsgraph.graph().new_node_effect_node_control(
            jsgraph.simplified().check_maps(
                CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None),
                self.maps,
                feedback,
            ),
            if !object.is_null() { object } else { self.object },
            *effect,
            control,
        ));
        self.set_guarded();
    }

    /// These methods provide a guard.
    ///
    /// Returns true iff maps were already reliable or stability dependencies were
    /// successfully recorded.
    pub unsafe fn rely_on_maps_via_stability(&self, dependencies: Ptr<CompilationDependencies>) -> bool {
        check!(self.have_maps(), c"HaveMaps()");
        self.rely_on_maps_helper(
            dependencies,
            Ptr::null(),
            Ptr::null(),
            Control::new(Ptr::null()),
            Ptr::to(&mut FeedbackSource::new()),
        )
    }

    /// Records stability dependencies if possible, otherwise it inserts map
    /// checks. Does nothing if maps were already reliable. Returns true iff
    /// dependencies were taken.
    pub unsafe fn rely_on_maps_prefer_stability(
        &self,
        dependencies: Ptr<CompilationDependencies>,
        jsgraph: Ptr<JSGraph>,
        effect: Ptr<Effect>,
        control: Control,
        feedback: Ptr<FeedbackSource>,
    ) -> bool {
        check!(self.have_maps(), c"HaveMaps()");
        if self.safe() {
            return false;
        }
        if self.rely_on_maps_via_stability(dependencies) {
            return true;
        }
        check!(
            self.rely_on_maps_helper(Ptr::null(), jsgraph, effect, control, feedback),
            c"RelyOnMapsHelper(nullptr, jsgraph, effect, control, feedback)"
        );
        false
    }

    pub unsafe fn rely_on_maps_helper(
        &self,
        dependencies: Ptr<CompilationDependencies>,
        jsgraph: Ptr<JSGraph>,
        effect: Ptr<Effect>,
        control: Control,
        feedback: Ptr<FeedbackSource>,
    ) -> bool {
        if self.safe() {
            return true;
        }
        let is_stable = |map: MapRef| map.is_stable();
        if !dependencies.is_null() && all_of_3::<_, _, _, MapRef>(self.maps.begin(), self.maps.end(), is_stable) {
            let begin = self.maps.begin();
            let end = self.maps.end();
            while begin.ne(end) {
                let map = begin.deref();
                dependencies.depend_on_stable_map(map);
                begin.inc();
            }
            self.set_guarded();
            true
        } else if feedback.is_valid() {
            self.insert_map_checks(jsgraph, effect, control, feedback, Ptr::null());
            true
        } else {
            false
        }
    }

    /// Internally marks the maps as reliable (thus bypassing the safety check) and
    /// returns the no_change reduction. USE THIS ONLY WHEN RETURNING, e.g.:
    ///   if (foo) return inference.no_change();
    pub unsafe fn no_change(&self) -> Reduction {
        self.set_guarded();
        self.maps.clear(); // Just to make some CHECKs fail if {this} gets used after.
        Reducer::no_change()
    }
}
