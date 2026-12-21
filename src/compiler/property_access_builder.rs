// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/property-access-builder.cc, src/compiler/property-access-builder.h

use crate::instance_types;
use crate::include::v8_internal::EXTERNAL_POINTER_NULL_TAG;
use crate::lib::algorithm::find_if_3;
use crate::lib::optional::optional_2;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::heap_refs::{
    MapRef, NameRef, ObjectData, ObjectRef, OptionalJSObjectRef, OptionalMapRef, ZoneCompactSetTraitsMapRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::simplified_operator::{CheckMapsFlag, FieldAccess, SimplifiedOperatorBuilder};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::{ElementsKind, is_rab_gsab_typed_array_elements_kind};
use crate::src::objects::property_details::{PropertyKind, Representation, RepresentationKind};
use crate::src::sandbox::trusted_pointer_tag::TRUSTED_POINTER_NULL_TAG;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessBuilder {
    pub jsgraph: Ptr<JSGraph>,
    pub broker: Ptr<JSHeapBroker>,
}

impl PropertyAccessBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: Ptr<JSGraph>, broker: Ptr<JSHeapBroker>) -> Self { Self { jsgraph, broker } }

    #[inline]
    pub unsafe fn jsgraph(self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn dependencies(self) -> Ptr<CompilationDependencies> { self.broker.dependencies() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.jsgraph().simplified() }
}

pub unsafe fn has_only_string_maps(broker: Ptr<JSHeapBroker>, maps: Ptr<ZoneVector<MapRef>>) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if !map.is_string_map() {
            return false;
        }
    }
    true
}

pub unsafe fn has_only_string_wrapper_maps(broker: Ptr<JSHeapBroker>, maps: Ptr<ZoneVector<MapRef>>) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if !map.is_js_primitive_wrapper_map() {
            return false;
        }
        let elements_kind = map.elements_kind();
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
    broker: Ptr<JSHeapBroker>,
    maps: Ptr<ZoneVector<MapRef>>,
) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if !map.is_js_typed_array_map() {
            return false;
        }
        if is_rab_gsab_typed_array_elements_kind(map.elements_kind()) {
            return false;
        }
    }
    true
}

pub unsafe fn has_only_number_maps(broker: Ptr<JSHeapBroker>, maps: Ptr<ZoneVector<MapRef>>) -> bool {
    for map in rt::values(maps.begin(), maps.end()) {
        if map.instance_type() != instance_types::HEAP_NUMBER_TYPE {
            return false;
        }
    }
    true
}

impl PropertyAccessBuilder {
    /// Builds the appropriate string check if the maps are only string
    /// maps.
    pub unsafe fn try_build_string_check(
        &self,
        broker: Ptr<JSHeapBroker>,
        maps: Ptr<ZoneVector<MapRef>>,
        receiver: Ptr<Ptr<Node>>,
        effect: Ptr<Effect>,
        control: Control,
    ) -> bool {
        if has_only_string_maps(broker, maps) {
            // Monormorphic string access (ignoring the fact that there are multiple
            // String maps).
            *receiver.m() = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_string(Ptr::to(&mut FeedbackSource::new())),
                *receiver,
                *effect,
                control,
            ));
            return true;
        }
        false
    }

    /// Builds a number check if all maps are number maps.
    pub unsafe fn try_build_number_check(
        &self,
        broker: Ptr<JSHeapBroker>,
        maps: Ptr<ZoneVector<MapRef>>,
        receiver: Ptr<Ptr<Node>>,
        effect: Ptr<Effect>,
        control: Control,
    ) -> bool {
        if has_only_number_maps(broker, maps) {
            // Monomorphic number access (we also deal with Smis here).
            *receiver.m() = effect.assign(self.graph().new_node_effect_node_control(
                self.simplified().check_number(Ptr::to(&mut FeedbackSource::new())),
                *receiver,
                *effect,
                control,
            ));
            return true;
        }
        false
    }

    pub unsafe fn build_check_maps(
        &self,
        object: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
        maps: Ptr<ZoneVector<MapRef>>,
        has_deprecated_map_without_migration_target: bool,
    ) {
        let m = HeapObjectMatcher::new(object);
        if m.has_resolved_value() {
            let object_map = m.ref_(self.broker()).map(self.broker());
            if object_map.is_stable() {
                for map in rt::values(maps.begin(), maps.end()) {
                    if map.equals(object_map.base.base) {
                        self.dependencies().depend_on_stable_map(object_map);
                        return;
                    }
                }
            }
        }
        let map_set = ZoneCompactSet::<MapRef>::new();
        let mut has_migration_target = false;
        for map in rt::values(maps.begin(), maps.end()) {
            map_set.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(map, self.graph().zone());
            if map.is_migration_target() {
                has_migration_target = true;
            }
        }
        let mut flags = CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::None);
        if has_migration_target {
            flags = CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstance);
        } else if has_deprecated_map_without_migration_target {
            flags = CheckMapsFlags::from_flag_check_maps_flag(CheckMapsFlag::TryMigrateInstanceAndDeopt);
        }
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_maps(flags, map_set, Ptr::to(&mut FeedbackSource::new())),
            object,
            *effect,
            control,
        ));
    }

    pub unsafe fn build_check_value(
        &self,
        receiver: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
        value: ObjectRef,
    ) -> Ptr<Node> {
        if value.is_heap_object() {
            let m = HeapObjectMatcher::new(receiver);
            if m.is(Ptr::to(&mut value.as_heap_object().object())) {
                return receiver;
            }
        }
        let expected = self.jsgraph().constant_no_hole_object_ref(value, self.broker());
        let check = self.graph().new_node_with_2_nodes(self.simplified().reference_equal(), receiver, expected);
        effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_if(DeoptimizeReason::WrongValue, Ptr::to(&mut FeedbackSource::new())),
            check,
            *effect,
            control,
        ));
        expected
    }

    pub unsafe fn build_check_smi(
        &self,
        value: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> Ptr<Node> {
        let smi_value = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_smi(feedback_source.p()),
            value,
            *effect,
            control,
        ));
        smi_value
    }

    pub unsafe fn build_check_number(
        &self,
        value: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> Ptr<Node> {
        let number = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_number(feedback_source.p()),
            value,
            *effect,
            control,
        ));
        number
    }

    pub unsafe fn build_check_number_fits_int32(
        &self,
        value: Ptr<Node>,
        effect: Ptr<Effect>,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> Ptr<Node> {
        let number = effect.assign(self.graph().new_node_effect_node_control(
            self.simplified().check_number_fits_int32(feedback_source.p()),
            value,
            *effect,
            control,
        ));
        number
    }

    /// Returns a node with the holder for the property access described by
    /// {access_info}.
    pub unsafe fn resolve_holder(
        &self,
        access_info: Ptr<PropertyAccessInfo>,
        lookup_start_object: Ptr<Node>,
    ) -> Ptr<Node> {
        let holder = access_info.holder();
        if holder.has_value() {
            return self.jsgraph().constant_no_hole_object_ref(holder.value().base.base.base, self.broker());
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
        &self,
        access_info: Ptr<PropertyAccessInfo>,
    ) -> optional_2<Ptr<Node>> {
        rt::dcheck!(false);
        rt::dcheck!(access_info.is_dictionary_proto_data_constant());
        let index = access_info.dictionary_index();
        let value = Ptr::to(&mut access_info.holder().arrow()).arrow().get_own_dictionary_property(
            self.broker(),
            index,
            self.dependencies(),
        );
        if !value.to_bool() {
            return optional_2::new();
        }
        let range = access_info.lookup_start_object_maps();
        for mut map in rt::values(range.begin(), range.end()) {
            // Non-JSReceivers that passed AccessInfoFactory::compute_property_access_info
            // must have different lookup start map.
            if !map.is_js_receiver_map() {
                // Perform the implicit ToObject for primitives here.
                // Implemented according to ES6 section 7.3.2 GetV (V, P).
                let constructor = self.broker().target_native_context().get_constructor_function(self.broker(), map);
                if !constructor.has_value() {
                    return optional_2::new();
                }
                map = Ptr::to(&mut constructor.arrow()).arrow().initial_map(self.broker());
                rt::dcheck!(map.is_js_object_map());
            }
            self.dependencies().depend_on_constant_in_dictionary_prototype_chain(
                map,
                access_info.name(),
                value.value_object_ref(),
                PropertyKind::Data,
            );
        }
        optional_2::from_value(self.jsgraph().constant_no_hole_object_ref(value.value_object_ref(), self.broker()))
    }

    pub unsafe fn try_fold_load_constant_data_field(
        &self,
        name: NameRef,
        access_info: Ptr<PropertyAccessInfo>,
        mut lookup_start_object: Ptr<Node>,
    ) -> Ptr<Node> {
        if !access_info.is_fast_data_constant() {
            return Ptr::null();
        }
        // First, determine if we have a constant holder to load from.
        let mut holder = access_info.holder();
        // If {access_info} has a holder, just use it.
        if !holder.has_value() {
            // Otherwise, try to match the {lookup_start_object} as a constant.
            if matches!(lookup_start_object.opcode(), IrOpcodeValue::CheckString)
                || matches!(lookup_start_object.opcode(), IrOpcodeValue::CheckStringOrStringWrapper)
            {
                // Bypassing Check inputs in order to allow constant folding.
                lookup_start_object = lookup_start_object.input_at(0);
            }
            let m = HeapObjectMatcher::new(lookup_start_object);
            if !m.has_resolved_value() || !m.ref_(self.broker()).is_js_object() {
                return Ptr::null();
            }
            // Let us make sure the actual map of the constant lookup_start_object is
            // among the maps in {access_info}.
            let lookup_start_object_map = m.ref_(self.broker()).map(self.broker());
            if find_if_3(
                access_info.lookup_start_object_maps().begin(),
                access_info.lookup_start_object_maps().end(),
                move |map: MapRef| map.equals(lookup_start_object_map.base.base),
            ) == access_info.lookup_start_object_maps().end()
            {
                // The map of the lookup_start_object is not in the feedback, let us bail
                // out.
                return Ptr::null();
            }
            holder = OptionalJSObjectRef::from_ref_js_object_ref(m.ref_(self.broker()).as_js_object());
        }
        if access_info.field_representation().is_double() {
            let value = Ptr::to(&mut holder.arrow()).arrow().get_own_fast_constant_double_property(
                self.broker(),
                access_info.field_index(),
                self.dependencies(),
            );
            return if value.base.has_value() {
                self.jsgraph().constant_no_hole_float64(*value.deref_mut_2())
            } else {
                Ptr::null()
            };
        }
        let value = Ptr::to(&mut holder.arrow()).arrow().get_own_fast_constant_data_property(
            self.broker(),
            access_info.field_representation(),
            access_info.field_index(),
            self.dependencies(),
        );
        if value.has_value() {
            self.jsgraph().constant_no_hole_object_ref(value.deref_object_ref(), self.broker())
        } else {
            Ptr::null()
        }
    }

    pub unsafe fn build_load_data_field_node(
        &self,
        name: NameRef,
        holder: Ptr<Node>,
        field_access: Ptr<FieldAccess>,
        is_inobject: bool,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        let mut storage = holder;
        if !is_inobject {
            let mut t = rt::room!(FieldAccess);
            *effect.m() = self.graph().new_node_with_3_nodes(
                self.simplified().load_field({
                    t = AccessBuilder::for_js_object_properties_or_hash_known_pointer();
                    t.p()
                }),
                storage,
                *effect,
                *control,
            );
            storage = *effect;
        }
        if matches!(field_access.machine_type.representation(), MachineRepresentation::Float64) {
            if self.dependencies().is_null() {
                rt::local!(
                    storage_access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        field_access.offset,
                        MaybeHandle::from_handle(name.object()),
                        OptionalMapRef::new(),
                        Type::any(),
                        MachineType::AnyTagged(),
                        WriteBarrierKind::PointerWriteBarrier,
                        c"BuildLoadDataField".p(),
                        field_access.const_field_info,
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        SharedFlag::new(false)
                    )
                );
                *effect.m() = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(storage_access),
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
                *effect.m() = self.graph().new_node_with_3_nodes(
                    self.simplified().check_heap_object(),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
                let map: Ptr<Node> = {
                    let mut t = rt::room!(FieldAccess);
                    *effect.m() = self.graph().new_node_with_3_nodes(
                        self.simplified().load_field({
                            t = AccessBuilder::for_map(WriteBarrierKind::MapWriteBarrier, SharedFlag::new(false));
                            t.p()
                        }),
                        storage,
                        *effect,
                        *control,
                    );
                    *effect
                };
                let is_heap_number = self.graph().new_node(
                    self.simplified().reference_equal(),
                    map,
                    self.jsgraph().heap_number_map_constant(),
                );
                *effect.m() = self.graph().new_node_with_3_nodes(
                    self.simplified().check_if(DeoptimizeReason::NotAHeapNumber, Ptr::to(&mut FeedbackSource::new())),
                    is_heap_number,
                    *effect,
                    *control,
                );
            } else {
                rt::local!(
                    storage_access = FieldAccess::construct(
                        BaseTaggedness::TaggedBase,
                        field_access.offset,
                        MaybeHandle::from_handle(name.object()),
                        OptionalMapRef::new(),
                        Type::other_internal(),
                        MachineType::TaggedPointer(),
                        WriteBarrierKind::PointerWriteBarrier,
                        c"BuildLoadDataField".p(),
                        field_access.const_field_info,
                        false,
                        EXTERNAL_POINTER_NULL_TAG,
                        TRUSTED_POINTER_NULL_TAG,
                        false,
                        false,
                        SharedFlag::new(false)
                    )
                );
                *effect.m() = self.graph().new_node_with_3_nodes(
                    self.simplified().load_field(storage_access),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
            }
            let mut value_field_access = AccessBuilder::for_heap_number_value();
            value_field_access.const_field_info = field_access.const_field_info;
            field_access.assign(value_field_access.p());
        }
        *effect.m() =
            self.graph().new_node_with_3_nodes(self.simplified().load_field(field_access), storage, *effect, *control);
        let value = *effect;
        value
    }

    /// Builds the actual load for data-field and data-constant-field
    /// properties (without heap-object or map checks).
    pub unsafe fn build_load_data_field(
        &self,
        name: NameRef,
        access_info: Ptr<PropertyAccessInfo>,
        lookup_start_object: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
    ) -> Ptr<Node> {
        // DCHECK(access_info.IsDataField() || access_info.is_fast_data_constant());
        let value = self.try_fold_load_constant_data_field(name, access_info, lookup_start_object);
        if !value.is_null() {
            return value;
        }
        let field_representation = Self::convert_representation(access_info.field_representation());
        let storage = self.resolve_holder(access_info, lookup_start_object);
        rt::local!(
            field_access = FieldAccess::construct(
                BaseTaggedness::TaggedBase,
                access_info.field_index().offset(),
                MaybeHandle::from_handle(name.object()),
                OptionalMapRef::new(),
                access_info.field_type(),
                MachineType::TypeForRepresentation(field_representation, true),
                WriteBarrierKind::FullWriteBarrier,
                c"BuildLoadDataField".p(),
                access_info.get_const_field_info(),
                false,
                EXTERNAL_POINTER_NULL_TAG,
                TRUSTED_POINTER_NULL_TAG,
                false,
                false,
                SharedFlag::new(false)
            )
        );
        if matches!(
            field_representation,
            MachineRepresentation::TaggedPointer | MachineRepresentation::CompressedPointer
        ) {
            // Remember the map of the field value, if its map is stable. This is
            // used by the LoadElimination to eliminate map checks on the result.
            let field_map = access_info.field_map();
            if field_map.has_value() {
                if Ptr::to(&mut field_map.arrow()).arrow().is_stable() {
                    self.dependencies().depend_on_stable_map(field_map.value());
                    field_access.m().map = field_map;
                    field_access.m().type_ = Type::for_(field_map.deref(), self.broker());
                }
            }
        }
        self.build_load_data_field_node(
            name,
            storage,
            field_access,
            access_info.field_index().is_inobject(),
            effect,
            control,
        )
    }

    /// Builds the actual load for dictionary field properties.
    pub unsafe fn build_load_dictionary_field(
        &self,
        name: NameRef,
        access_info: Ptr<PropertyAccessInfo>,
        lookup_start_object: Ptr<Node>,
        receiver: Ptr<Node>,
        effect: Ptr<Ptr<Node>>,
        control: Ptr<Ptr<Node>>,
        source: Ptr<FeedbackSource>,
        context: Ptr<Node>,
        frame_state: Ptr<Node>,
    ) -> Ptr<Node> {
        rt::dcheck!(!false);
        rt::dcheck!(access_info.is_dictionary_data_field());
        rt::dcheck!(source.is_valid());
        let value = self.graph().new_node_with_6_nodes(
            self.simplified().load_dictionary_field(
                access_info.dictionary_index(),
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
        *effect.m() = value;
        *control.m() = value;
        value
    }
}
