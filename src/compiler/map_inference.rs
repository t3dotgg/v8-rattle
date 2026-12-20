// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/map-inference.cc, src/compiler/map-inference.h

use crate::lib::__algorithm::any_of::__Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_80bc1;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::graph_reducer::{Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ObjectRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, check_maps_flag};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::__algorithm::all_of::{
    __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_0afc8,
    __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_f6a61,
};
use crate::src::objects::instance_type::{InstanceType, IsJSReceiver_InstanceType, IsString_InstanceType};
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};

impl MapInference {
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, object: *mut Node, effect: Effect) {
        (*this).broker_ = broker;
        (*this).object_ = object;
        (*this).maps_ = ZoneCompactSet::<MapRef>::new();
        let result = NodeProperties::InferMapsUnsafe((*this).broker_, (*this).object_, effect, &raw mut (*this).maps_);
        (*this).maps_state_ = if result == NodeProperties::kUnreliableMaps {
            Self::kUnreliableDontNeedGuard
        } else {
            Self::kReliableOrGuarded
        };
    }

    /// The destructor checks that the information has been made reliable (if
    /// necessary) and force-crashes if not.
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(Self::Safe(this), V8_Fatal, c"Safe()");
    }

    pub unsafe fn Safe(this: *const Self) -> bool { (*this).maps_state_ != Self::kUnreliableNeedGuard }

    pub unsafe fn SetNeedGuardIfUnreliable(this: *mut Self) {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        if (*this).maps_state_ == Self::kUnreliableDontNeedGuard {
            (*this).maps_state_ = Self::kUnreliableNeedGuard;
        }
    }

    pub unsafe fn SetGuarded(this: *mut Self) { (*this).maps_state_ = Self::kReliableOrGuarded; }

    /// Is there any information at all?
    pub unsafe fn HaveMaps(this: *const Self) -> bool { !(*this).maps_.is_empty() }

    /// These queries don't require a guard.
    ///
    pub unsafe fn AllOfInstanceTypesAreJSReceiver(this: *const Self) -> bool {
        rt::temp!(t_1, __Cr_function_8eaa9<InstanceType, bool>);
        __Cr_function_8eaa9::<InstanceType, bool>::__Cr_ctor_fn_void_fn_647_62ca2(
            t_1.p(),
            Some(IsJSReceiver_InstanceType),
        );
        Self::AllOfInstanceTypesUnsafe(this, t_1.live())
    }

    /// Here, {type} must not be a String type.
    pub unsafe fn AllOfInstanceTypesAre(this: *const Self, type_: InstanceType) -> bool {
        rt::check!(!IsString_InstanceType(type_), V8_Fatal, c"!InstanceTypeChecker::IsString(type)");
        {
            rt::temp!(t_1, __Cr_function_8eaa9<InstanceType, bool>);
            __Cr_function_8eaa9::<InstanceType, bool>::__Cr_ctor_Lambda_void_Lambda_647_6e3d1(
                t_1.p(),
                MapInference_AllOfInstanceTypesAre_Lambda { type_ },
            );
            Self::AllOfInstanceTypesUnsafe(this, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_AllOfInstanceTypesAre_Lambda {
    pub type_: InstanceType,
}

impl MapInference_AllOfInstanceTypesAre_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, other: InstanceType) -> bool { (*this).type_ == other }
}

impl MapInference {
    pub unsafe fn AnyOfInstanceTypesAre(this: *const Self, type_: InstanceType) -> bool {
        rt::check!(!IsString_InstanceType(type_), V8_Fatal, c"!InstanceTypeChecker::IsString(type)");
        {
            rt::temp!(t_1, __Cr_function_8eaa9<InstanceType, bool>);
            __Cr_function_8eaa9::<InstanceType, bool>::__Cr_ctor_Lambda_void_Lambda_647_05d12(
                t_1.p(),
                MapInference_AnyOfInstanceTypesAre_Lambda { type_ },
            );
            Self::AnyOfInstanceTypesUnsafe(this, t_1.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_AnyOfInstanceTypesAre_Lambda {
    pub type_: InstanceType,
}

impl MapInference_AnyOfInstanceTypesAre_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, other: InstanceType) -> bool { (*this).type_ == other }
}

impl MapInference {
    pub unsafe fn AllOfInstanceTypes(this: *mut Self, f: *mut __Cr_function_8eaa9<InstanceType, bool>) -> bool {
        Self::SetNeedGuardIfUnreliable(this);
        Self::AllOfInstanceTypesUnsafe(
            this,
            &mut rt::scoped(__Cr_function_8eaa9::<InstanceType, bool>::__Cr_new_function_fn_ref_7d95f(f)).0,
        )
    }

    pub unsafe fn AllOfInstanceTypesUnsafe(this: *const Self, f: *mut __Cr_function_8eaa9<InstanceType, bool>) -> bool {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        let mut instance_type = MapInference_AllOfInstanceTypesUnsafe_Lambda {
            f: __Cr_function_8eaa9::<InstanceType, bool>::__Cr_new_function_fn_ref_7d95f(f),
        };
        let _instance_type = rt::guard(&raw mut instance_type);
        __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_f6a61(
            ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps_),
            ZoneCompactSet::<MapRef>::end(&raw const (*this).maps_),
            &mut rt::scoped(MapInference_AllOfInstanceTypesUnsafe_Lambda::new(&raw const instance_type)).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_AllOfInstanceTypesUnsafe_Lambda {
    pub f: __Cr_function_8eaa9<InstanceType, bool>,
}

impl rt::Destroy for MapInference_AllOfInstanceTypesUnsafe_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda) {
        MapInference_AllOfInstanceTypesUnsafe_Lambda::dtor(this)
    }
}

impl MapInference_AllOfInstanceTypesUnsafe_Lambda {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { f: __Cr_function_8eaa9::<InstanceType, bool>::__Cr_new_function_fn_ref_7d95f(&raw const (*p1).f) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        __Cr_function_8eaa9::<InstanceType, bool>::__Cr_call_T_const_a7ced(
            &raw const (*this).f,
            MapRef::instance_type(&raw const map),
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_8eaa9::<InstanceType, bool>::__Cr_dtor_30049(&raw mut (*this).f);
    }
}

impl MapInference {
    pub unsafe fn AnyOfInstanceTypesUnsafe(this: *const Self, f: *mut __Cr_function_8eaa9<InstanceType, bool>) -> bool {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        let mut instance_type = MapInference_AnyOfInstanceTypesUnsafe_Lambda {
            f: __Cr_function_8eaa9::<InstanceType, bool>::__Cr_new_function_fn_ref_7d95f(f),
        };
        let _instance_type = rt::guard(&raw mut instance_type);
        __Cr_any_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_35_80bc1(
            ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps_),
            ZoneCompactSet::<MapRef>::end(&raw const (*this).maps_),
            &mut rt::scoped(MapInference_AnyOfInstanceTypesUnsafe_Lambda::new(&raw const instance_type)).0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_AnyOfInstanceTypesUnsafe_Lambda {
    pub f: __Cr_function_8eaa9<InstanceType, bool>,
}

impl rt::Destroy for MapInference_AnyOfInstanceTypesUnsafe_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInference_AnyOfInstanceTypesUnsafe_Lambda) {
        MapInference_AnyOfInstanceTypesUnsafe_Lambda::dtor(this)
    }
}

impl MapInference_AnyOfInstanceTypesUnsafe_Lambda {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { f: __Cr_function_8eaa9::<InstanceType, bool>::__Cr_new_function_fn_ref_7d95f(&raw const (*p1).f) }
    }

    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        __Cr_function_8eaa9::<InstanceType, bool>::__Cr_call_T_const_a7ced(
            &raw const (*this).f,
            MapRef::instance_type(&raw const map),
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_8eaa9::<InstanceType, bool>::__Cr_dtor_30049(&raw mut (*this).f);
    }
}

impl MapInference {
    /// These queries require a guard. (Even instance types are generally not
    /// reliable because of how the representation of a string can change.)
    pub unsafe fn GetMaps(this: *mut Self) -> *const ZoneCompactSet<MapRef> {
        Self::SetNeedGuardIfUnreliable(this);
        &raw const (*this).maps_
    }

    pub unsafe fn Is(this: *mut Self, expected_map: MapRef) -> bool {
        if !Self::HaveMaps(this) {
            return false;
        }
        if (*this).maps_.size::<ObjectData>() != 1 {
            return false;
        }
        ObjectRef::equals(
            &mut (*this).maps_.internal_at_usize_const_2c610(0) as *mut MapRef as *const ObjectRef,
            expected_map.base.base,
        )
    }

    /// Inserts map checks even if maps were already reliable.
    pub unsafe fn InsertMapChecks(
        this: *mut Self,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        rt::check!((*feedback).IsValid(), V8_Fatal, c"feedback.IsValid()");
        Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                MachineGraph::graph(jsgraph as *const MachineGraph),
                SimplifiedOperatorBuilder::CheckMaps(
                    JSGraph::simplified(jsgraph),
                    Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone),
                    (*this).maps_,
                    feedback,
                ),
                (*this).object_,
                *effect,
                control,
            ),
        );
        Self::SetGuarded(this);
    }

    /// These methods provide a guard.
    ///
    /// Returns true iff maps were already reliable or stability dependencies were
    /// successfully recorded.
    pub unsafe fn RelyOnMapsViaStability(this: *mut Self, dependencies: *mut CompilationDependencies) -> bool {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        Self::RelyOnMapsHelper(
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
    pub unsafe fn RelyOnMapsPreferStability(
        this: *mut Self,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) -> bool {
        rt::check!(Self::HaveMaps(this), V8_Fatal, c"HaveMaps()");
        if Self::Safe(this) {
            return false;
        }
        if Self::RelyOnMapsViaStability(this, dependencies) {
            return true;
        }
        rt::check!(
            Self::RelyOnMapsHelper(
                this,
                std::ptr::null_mut::<CompilationDependencies>(),
                jsgraph,
                effect,
                control,
                feedback
            ),
            V8_Fatal,
            c"RelyOnMapsHelper(nullptr, jsgraph, effect, control, feedback)"
        );
        false
    }

    pub unsafe fn RelyOnMapsHelper(
        this: *mut Self,
        dependencies: *mut CompilationDependencies,
        jsgraph: *mut JSGraph,
        effect: *mut Effect,
        control: Control,
        feedback: *const FeedbackSource,
    ) -> bool {
        if Self::Safe(this) {
            return true;
        }
        let is_stable = MapInference_RelyOnMapsHelper_Lambda { _empty: 0 };
        if !dependencies.is_null()
            && __Cr_all_of_const_iterator_Lambda_const_iterator_const_iterator_Lambda_39_0afc8(
                ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps_),
                ZoneCompactSet::<MapRef>::end(&raw const (*this).maps_),
                is_stable,
            )
        {
            let mut begin_1 = ZoneCompactSet::<MapRef>::begin(&raw const (*this).maps_);
            let end_1 = ZoneCompactSet::<MapRef>::end(&raw const (*this).maps_);
            while begin_1.op_ne(end_1) {
                let map = begin_1.op_deref();
                CompilationDependencies::DependOnStableMap(dependencies, map);
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
            }
            Self::SetGuarded(this);
            true
        } else if (*feedback).IsValid() {
            Self::InsertMapChecks(this, jsgraph, effect, control, feedback);
            true
        } else {
            false
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapInference_RelyOnMapsHelper_Lambda {
    pub _empty: u8,
}

impl MapInference_RelyOnMapsHelper_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool { MapRef::is_stable(&raw const map) }
}

impl MapInference {
    /// Internally marks the maps as reliable (thus bypassing the safety check) and
    /// returns the NoChange reduction. USE THIS ONLY WHEN RETURNING, e.g.:
    ///   if (foo) return inference.NoChange();
    pub unsafe fn NoChange(this: *mut Self) -> Reduction {
        Self::SetGuarded(this);
        ZoneCompactSet::<MapRef>::clear(&raw mut (*this).maps_); // Just to make some CHECKs fail if {this} gets used after.
        Reducer::NoChange()
    }
}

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
    pub broker_: *mut JSHeapBroker,
    pub object_: *mut Node,
    pub maps_: ZoneCompactSet<MapRef>,
    pub maps_state_: MapInference_Enum,
}

impl rt::Destroy for MapInference {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapInference) { MapInference::dtor(this) }
}

pub type MapInference_Enum = u32;
impl MapInference {
    pub const kReliableOrGuarded: MapInference_Enum = 0;
    pub const kUnreliableDontNeedGuard: MapInference_Enum = 1;
    pub const kUnreliableNeedGuard: MapInference_Enum = 2;
}
