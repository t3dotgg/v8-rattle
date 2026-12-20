// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/property-access-builder.cc, src/compiler/property-access-builder.h

use crate::instance_types;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::algorithm::find_if_2;
use crate::lib::optional::optional;
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{
    ArrowOperatorHelper, HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef,
    OptionalRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::{HeapObjectMatcherImpl, ValueMatcherHeapObject};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::{CheckMapsFlag, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::{ElementsKind, is_rab_gsab_typed_array_elements_kind};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::property_details::{PropertyKind, Representation, RepresentationKind};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessBuilder {
    pub jsgraph: *mut JSGraph,
    pub broker: *mut JSHeapBroker,
}

impl PropertyAccessBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: *mut JSGraph, broker: *mut JSHeapBroker) -> Self { Self { jsgraph, broker } }

    #[inline]
    pub unsafe fn jsgraph(self) -> *mut JSGraph { self.jsgraph }

    #[inline]
    pub unsafe fn broker(self) -> *mut JSHeapBroker { self.broker }

    #[inline]
    pub unsafe fn dependencies(self) -> *mut CompilationDependencies { JSHeapBroker::dependencies(self.broker) }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph((*this).jsgraph() as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate((*this).jsgraph()) }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common((*this).jsgraph() as *const MachineGraph)
    }

    pub unsafe fn simplified(this: *const Self) -> *mut SimplifiedOperatorBuilder {
        JSGraph::simplified((*this).jsgraph())
    }
}

pub unsafe fn has_only_string_maps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::is_string_map(&raw const map) {
            return false;
        }
    }
    true
}

pub unsafe fn has_only_string_wrapper_maps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::is_js_primitive_wrapper_map(&raw const map) {
            return false;
        }
        let elements_kind = MapRef::elements_kind(&raw const map);
        if !matches!(
            elements_kind,
            ElementsKind::FAST_STRING_WRAPPER_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
        ) {
            return false;
        }
    }
    true
}

pub unsafe fn has_only_non_resizable_typed_array_maps(
    broker: *mut JSHeapBroker,
    maps: *const ZoneVector<MapRef>,
) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::is_js_typed_array_map(&raw const map) {
            return false;
        }
        if is_rab_gsab_typed_array_elements_kind(MapRef::elements_kind(&raw const map)) {
            return false;
        }
    }
    true
}

pub unsafe fn has_only_number_maps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if MapRef::instance_type(&raw const map) != instance_types::HEAP_NUMBER_TYPE {
            return false;
        }
    }
    true
}

impl PropertyAccessBuilder {
    /// Builds the appropriate string check if the maps are only string
    /// maps.
    pub unsafe fn try_build_string_check(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        maps: *const ZoneVector<MapRef>,
        receiver: *mut *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> bool {
        if has_only_string_maps(broker, maps) {
            // Monormorphic string access (ignoring the fact that there are multiple
            // String maps).
            *receiver = Effect::assign(
                effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_string(Self::simplified(this), &FeedbackSource::new()),
                    *receiver,
                    *effect,
                    control,
                ),
            );
            return true;
        }
        false
    }

    /// Builds a number check if all maps are number maps.
    pub unsafe fn try_build_number_check(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        maps: *const ZoneVector<MapRef>,
        receiver: *mut *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> bool {
        if has_only_number_maps(broker, maps) {
            // Monomorphic number access (we also deal with Smis here).
            *receiver = Effect::assign(
                effect,
                TFGraph::new_node_effect_node_control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_number(Self::simplified(this), &FeedbackSource::new()),
                    *receiver,
                    *effect,
                    control,
                ),
            );
            return true;
        }
        false
    }

    pub unsafe fn build_check_maps(
        this: *mut Self,
        object: *mut Node,
        effect: *mut Effect,
        control: Control,
        maps: *const ZoneVector<MapRef>,
        has_deprecated_map_without_migration_target: bool,
    ) {
        let m = HeapObjectMatcherImpl::new(object);
        if ValueMatcherHeapObject::has_resolved_value(&raw const m.base) {
            let object_map =
                HeapObjectRef::map(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker()), (*this).broker());
            if MapRef::is_stable(&raw const object_map) {
                for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
                    if ObjectRef::equals(&raw const map.base.base, object_map.base.base) {
                        CompilationDependencies::depend_on_stable_map((*this).dependencies(), object_map);
                        return;
                    }
                }
            }
        }
        let mut map_set = ZoneCompactSet::<MapRef>::new();
        let mut has_migration_target = false;
        for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
            ZoneCompactSet::<MapRef>::insert(&raw mut map_set, map, TFGraph::zone(Self::graph(this)));
            if MapRef::is_migration_target(&raw const map) {
                has_migration_target = true;
            }
        }
        let mut flags = <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::None);
        if has_migration_target {
            flags = <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstance);
        } else if has_deprecated_map_without_migration_target {
            flags = <Flags<CheckMapsFlag, u8>>::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstanceAndDeopt);
        }
        Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_maps(Self::simplified(this), flags, map_set, &FeedbackSource::new()),
                object,
                *effect,
                control,
            ),
        );
    }

    pub unsafe fn build_check_value(
        this: *mut Self,
        receiver: *mut Node,
        effect: *mut Effect,
        control: Control,
        value: ObjectRef,
    ) -> *mut Node {
        if ObjectRef::is_heap_object(&raw const value) {
            let m = HeapObjectMatcherImpl::new(receiver);
            if HeapObjectMatcherImpl::is(
                &raw const m,
                &HeapObjectRef::object(&ObjectRef::as_heap_object(&raw const value)),
            ) {
                return receiver;
            }
        }
        let expected = JSGraph::constant_no_hole_object_ref((*this).jsgraph(), value, (*this).broker());
        let check = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
            receiver,
            expected,
        );
        Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_if(
                    Self::simplified(this),
                    DeoptimizeReason::WrongValue,
                    &FeedbackSource::new(),
                ),
                check,
                *effect,
                control,
            ),
        );
        expected
    }

    pub unsafe fn build_check_smi(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let smi_value = Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_smi(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        smi_value
    }

    pub unsafe fn build_check_number(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let number = Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_number(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        number
    }

    pub unsafe fn build_check_number_fits_int32(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let number = Effect::assign(
            effect,
            TFGraph::new_node_effect_node_control(
                Self::graph(this),
                SimplifiedOperatorBuilder::check_number_fits_int32(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        number
    }

    /// Returns a node with the holder for the property access described by
    /// {access_info}.
    pub unsafe fn resolve_holder(
        this: *mut Self,
        access_info: *const PropertyAccessInfo,
        lookup_start_object: *mut Node,
    ) -> *mut Node {
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            return JSGraph::constant_no_hole_object_ref(
                (*this).jsgraph(),
                holder.value().base.base.base,
                (*this).broker(),
            );
        }
        lookup_start_object
    }

    pub unsafe fn convert_representation(representation: Representation) -> MachineRepresentation {
        match representation.kind() {
            RepresentationKind::Smi => MachineRepresentation::TaggedSigned,
            RepresentationKind::Double => MachineRepresentation::Float64,
            RepresentationKind::HeapObject => MachineRepresentation::TaggedPointer,
            RepresentationKind::Tagged => MachineRepresentation::Tagged,
            _ => unreachable!(),
        }
    }

    /// Tries to load a constant value from a prototype object in dictionary mode
    /// and constant-folds it. Returns {} if the constant couldn't be safely
    /// retrieved.
    pub unsafe fn fold_load_dict_prototype_constant(
        this: *mut Self,
        access_info: *const PropertyAccessInfo,
    ) -> optional<*mut Node> {
        let index = PropertyAccessInfo::dictionary_index(access_info);
        let value = JSObjectRef::get_own_dictionary_property(
            ArrowOperatorHelper::<JSObjectRef>::arrow(&mut PropertyAccessInfo::holder(access_info).arrow()),
            (*this).broker(),
            index,
            (*this).dependencies(),
        );
        if !value.to_bool() {
            return optional::new_4();
        }
        let range = PropertyAccessInfo::lookup_start_object_maps(access_info);
        for mut map in rt::values(ZoneVector::<MapRef>::begin_const(range), ZoneVector::<MapRef>::end_const(range)) {
            // Non-JSReceivers that passed AccessInfoFactory::compute_property_access_info
            // must have different lookup start map.
            if !MapRef::is_js_receiver_map(&raw const map) {
                // Perform the implicit ToObject for primitives here.
                // Implemented according to ES6 section 7.3.2 GetV (V, P).
                let constructor = NativeContextRef::get_constructor_function(
                    &JSHeapBroker::target_native_context((*this).broker()),
                    (*this).broker(),
                    map,
                );
                if !constructor.has_value() {
                    return optional::new_4();
                }
                map = JSFunctionRef::initial_map(
                    ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut constructor.arrow()),
                    (*this).broker(),
                );
            }
            CompilationDependencies::depend_on_constant_in_dictionary_prototype_chain(
                (*this).dependencies(),
                map,
                PropertyAccessInfo::name(access_info),
                value.value_object_ref(),
                PropertyKind::Data,
            );
        }
        optional::from_v(JSGraph::constant_no_hole_object_ref(
            (*this).jsgraph(),
            value.value_object_ref(),
            (*this).broker(),
        ))
    }

    pub unsafe fn try_fold_load_constant_data_field(
        this: *mut Self,
        name: NameRef,
        access_info: *const PropertyAccessInfo,
        mut lookup_start_object: *mut Node,
    ) -> *mut Node {
        if !PropertyAccessInfo::is_fast_data_constant(access_info) {
            return std::ptr::null_mut::<Node>();
        }
        // First, determine if we have a constant holder to load from.
        let mut holder = PropertyAccessInfo::holder(access_info);
        // If {access_info} has a holder, just use it.
        if !holder.has_value() {
            // Otherwise, try to match the {lookup_start_object} as a constant.
            if matches!(Node::opcode(lookup_start_object), IrOpcodeValue::CheckString)
                || matches!(Node::opcode(lookup_start_object), IrOpcodeValue::CheckStringOrStringWrapper)
            {
                // Bypassing Check inputs in order to allow constant folding.
                lookup_start_object = Node::input_at(lookup_start_object, 0);
            }
            let m = HeapObjectMatcherImpl::new(lookup_start_object);
            if !ValueMatcherHeapObject::has_resolved_value(&raw const m.base)
                || !ObjectRef::is_js_object(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker()).base)
            {
                return std::ptr::null_mut::<Node>();
            }
            // Let us make sure the actual map of the constant lookup_start_object is
            // among the maps in {access_info}.
            let mut lookup_start_object_map =
                HeapObjectRef::map(&HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker()), (*this).broker());
            if find_if_2::<MapRef, TryFoldLoadConstantDataFieldClosure>(
                ZoneVector::<MapRef>::begin_const(PropertyAccessInfo::lookup_start_object_maps(access_info)),
                ZoneVector::<MapRef>::end_const(PropertyAccessInfo::lookup_start_object_maps(access_info)),
                TryFoldLoadConstantDataFieldClosure { lookup_start_object_map: &raw mut lookup_start_object_map },
            ) == ZoneVector::<MapRef>::end_const(PropertyAccessInfo::lookup_start_object_maps(access_info))
            {
                // The map of the lookup_start_object is not in the feedback, let us bail
                // out.
                return std::ptr::null_mut::<Node>();
            }
            holder = OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ObjectRef::as_js_object(
                &HeapObjectMatcherImpl::ref_(&raw const m, (*this).broker()).base,
            ));
        }
        if PropertyAccessInfo::field_representation(access_info).is_double() {
            let mut value = JSObjectRef::get_own_fast_constant_double_property(
                ArrowOperatorHelper::<JSObjectRef>::arrow(&mut holder.arrow()),
                (*this).broker(),
                PropertyAccessInfo::field_index(access_info),
                (*this).dependencies(),
            );
            return if value.base.base.base.base.base.has_value() {
                JSGraph::constant_no_hole_float64((*this).jsgraph(), *optional::<Float64>::deref_mut(&raw mut value))
            } else {
                std::ptr::null_mut::<Node>()
            };
        }
        let mut value = JSObjectRef::get_own_fast_constant_data_property(
            ArrowOperatorHelper::<JSObjectRef>::arrow(&mut holder.arrow()),
            (*this).broker(),
            PropertyAccessInfo::field_representation(access_info),
            PropertyAccessInfo::field_index(access_info),
            (*this).dependencies(),
        );
        if value.has_value() {
            JSGraph::constant_no_hole_object_ref((*this).jsgraph(), value.deref_object_ref(), (*this).broker())
        } else {
            std::ptr::null_mut::<Node>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryFoldLoadConstantDataFieldClosure {
    pub lookup_start_object_map: *mut MapRef,
}

impl TryFoldLoadConstantDataFieldClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        ObjectRef::equals(&raw const map.base.base, (*(*this).lookup_start_object_map).base.base)
    }
}

impl Call<MapRef, bool, 0, (), 0> for TryFoldLoadConstantDataFieldClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, map: MapRef) -> bool { TryFoldLoadConstantDataFieldClosure::call(this, map) }
}

impl PropertyAccessBuilder {
    pub unsafe fn build_load_data_field_node(
        this: *mut Self,
        name: NameRef,
        holder: *mut Node,
        field_access: *mut FieldAccess,
        is_inobject: bool,
        effect: *mut *mut Node,
        control: *mut *mut Node,
    ) -> *mut Node {
        let mut storage = holder;
        if !is_inobject {
            {
                let mut t = rt::room!(FieldAccess);
                *effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(Self::simplified(this), {
                        t = AccessBuilder::for_js_object_properties_or_hash_known_pointer();
                        &raw const t
                    }),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
            }
        }
        if matches!((*field_access).machine_type.representation(), MachineRepresentation::Float64) {
            if (*this).dependencies().is_null() {
                rt::local!(
                    storage_access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        (*field_access).offset,
                        MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
                        OptionalRef::<MapRef>::new(),
                        Type::any(),
                        MachineType::AnyTagged(),
                        WriteBarrierKind::PointerWriteBarrier,
                        c"BuildLoadDataField".as_ptr(),
                        (*field_access).const_field_info,
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false)
                    )
                );
                *effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(Self::simplified(this), storage_access),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
                // We expect the loaded value to be a heap number here. With
                // in-place field representation changes it is possible this is a
                // no longer a heap number without map transitions. If we haven't taken
                // a dependency on field representation, we should verify the loaded
                // value is a heap number.
                *effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_heap_object(Self::simplified(this)),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
                let map: *mut Node = {
                    let mut t = rt::room!(FieldAccess);
                    *effect = TFGraph::new_node_node_node_operator_3(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::load_field(Self::simplified(this), {
                            t = AccessBuilder::for_map(
                                WriteBarrierKind::MapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::from_move(false),
                            );
                            &raw const t
                        }),
                        storage,
                        *effect,
                        *control,
                    );
                    *effect
                };
                let is_heap_number = TFGraph::new_node::<Map>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::reference_equal(Self::simplified(this)),
                    map,
                    JSGraph::heap_number_map_constant((*this).jsgraph()),
                );
                *effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::check_if(
                        Self::simplified(this),
                        DeoptimizeReason::NotAHeapNumber,
                        &FeedbackSource::new(),
                    ),
                    is_heap_number,
                    *effect,
                    *control,
                );
            } else {
                rt::local!(
                    storage_access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        (*field_access).offset,
                        MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
                        OptionalRef::<MapRef>::new(),
                        Type::other_internal(),
                        MachineType::TaggedPointer(),
                        WriteBarrierKind::PointerWriteBarrier,
                        c"BuildLoadDataField".as_ptr(),
                        (*field_access).const_field_info,
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        StrongAlias::<SharedFlagTag, bool>::from_move(false)
                    )
                );
                *effect = TFGraph::new_node_node_node_operator_3(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::load_field(Self::simplified(this), storage_access),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
            }
            let mut value_field_access = AccessBuilder::for_heap_number_value();
            value_field_access.const_field_info = (*field_access).const_field_info;
            FieldAccess::assign(field_access, &raw const value_field_access);
        }
        *effect = TFGraph::new_node_node_node_operator_3(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_field(Self::simplified(this), field_access),
            storage,
            *effect,
            *control,
        );
        let value = *effect;
        value
    }

    /// Builds the actual load for data-field and data-constant-field
    /// properties (without heap-object or map checks).
    pub unsafe fn build_load_data_field(
        this: *mut Self,
        name: NameRef,
        access_info: *const PropertyAccessInfo,
        lookup_start_object: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
    ) -> *mut Node {
        let value = Self::try_fold_load_constant_data_field(this, name, access_info, lookup_start_object);
        if !value.is_null() {
            return value;
        }
        let field_representation = Self::convert_representation(PropertyAccessInfo::field_representation(access_info));
        let storage = Self::resolve_holder(this, access_info, lookup_start_object);
        rt::local!(
            field_access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                PropertyAccessInfo::field_index(access_info).offset(),
                MaybeHandle::<Name>::from_handle::<Name>(NameRef::object(&raw const name)),
                OptionalRef::<MapRef>::new(),
                PropertyAccessInfo::field_type(access_info),
                MachineType::TypeForRepresentation(field_representation, true),
                WriteBarrierKind::FullWriteBarrier,
                c"BuildLoadDataField".as_ptr(),
                PropertyAccessInfo::get_const_field_info(access_info),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                StrongAlias::<SharedFlagTag, bool>::from_move(false)
            )
        );
        if matches!(
            field_representation,
            MachineRepresentation::TaggedPointer | MachineRepresentation::CompressedPointer
        ) {
            // Remember the map of the field value, if its map is stable. This is
            // used by the LoadElimination to eliminate map checks on the result.
            let field_map = PropertyAccessInfo::field_map(access_info);
            if field_map.has_value() {
                if MapRef::is_stable(ArrowOperatorHelper::<MapRef>::arrow(&mut field_map.arrow())) {
                    CompilationDependencies::depend_on_stable_map((*this).dependencies(), field_map.value());
                    (*field_access).map = field_map;
                    (*field_access).type_ = Type::for_(field_map.deref(), (*this).broker());
                }
            }
        }
        Self::build_load_data_field_node(
            this,
            name,
            storage,
            field_access,
            PropertyAccessInfo::field_index(access_info).is_inobject(),
            effect,
            control,
        )
    }

    /// Builds the actual load for dictionary field properties.
    pub unsafe fn build_load_dictionary_field(
        this: *mut Self,
        name: NameRef,
        access_info: *const PropertyAccessInfo,
        lookup_start_object: *mut Node,
        receiver: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
        source: *const FeedbackSource,
        context: *mut Node,
        frame_state: *mut Node,
    ) -> *mut Node {
        let value = TFGraph::new_node_node_node_node_14(
            Self::graph(this),
            SimplifiedOperatorBuilder::load_dictionary_field(
                Self::simplified(this),
                PropertyAccessInfo::dictionary_index(access_info),
                name,
                source,
                receiver != lookup_start_object,
            ),
            lookup_start_object,
            receiver,
            context,
            frame_state,
            *effect,
            *control,
        );
        *effect = value;
        *control = value;
        value
    }
}
