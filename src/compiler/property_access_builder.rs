// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/property-access-builder.cc, src/compiler/property-access-builder.h

use crate::instance_types;
use crate::include::v8_internal::kExternalPointerNullTag;
use crate::lib::__algorithm::find_if::find_if_const_MapRef_ptr_Lambda;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::SharedFlagTag;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::access_info::PropertyAccessInfo;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::kTaggedBase;
use crate::src::compiler::heap_refs::{
    HeapObjectRef, JSFunctionRef, JSObjectRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef,
    OptionalRef_ArrowOperatorHelper,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Control, Effect, Node};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::simplified_operator::{FieldAccess, SimplifiedOperatorBuilder, check_maps_flag};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kMapWriteBarrier, kPointerWriteBarrier};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::elements_kind::{
    FAST_STRING_WRAPPER_ELEMENTS, IsRabGsabTypedArrayElementsKind, SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::property_details::{Representation, property_kind};
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::boxed_float::Float64;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

impl PropertyAccessBuilder {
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

pub unsafe fn HasOnlyStringMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::IsStringMap(&raw const map) {
            return false;
        }
    }
    true
}

pub unsafe fn HasOnlyStringWrapperMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::IsJSPrimitiveWrapperMap(&raw const map) {
            return false;
        }
        let elements_kind = MapRef::elements_kind(&raw const map);
        if elements_kind != FAST_STRING_WRAPPER_ELEMENTS && elements_kind != SLOW_STRING_WRAPPER_ELEMENTS {
            return false;
        }
    }
    true
}

pub unsafe fn HasOnlyNonResizableTypedArrayMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
    for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
        if !MapRef::IsJSTypedArrayMap(&raw const map) {
            return false;
        }
        if IsRabGsabTypedArrayElementsKind(MapRef::elements_kind(&raw const map)) {
            return false;
        }
    }
    true
}

pub unsafe fn HasOnlyNumberMaps(broker: *mut JSHeapBroker, maps: *const ZoneVector<MapRef>) -> bool {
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
    pub unsafe fn TryBuildStringCheck(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        maps: *const ZoneVector<MapRef>,
        receiver: *mut *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> bool {
        if HasOnlyStringMaps(broker, maps) {
            // Monormorphic string access (ignoring the fact that there are multiple
            // String maps).
            *receiver = Effect::op_assign(
                effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckString(Self::simplified(this), &FeedbackSource::new()),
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
    pub unsafe fn TryBuildNumberCheck(
        this: *mut Self,
        broker: *mut JSHeapBroker,
        maps: *const ZoneVector<MapRef>,
        receiver: *mut *mut Node,
        effect: *mut Effect,
        control: Control,
    ) -> bool {
        if HasOnlyNumberMaps(broker, maps) {
            // Monomorphic number access (we also deal with Smis here).
            *receiver = Effect::op_assign(
                effect,
                TFGraph::NewNode_Node_ptr_Effect_Control(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), &FeedbackSource::new()),
                    *receiver,
                    *effect,
                    control,
                ),
            );
            return true;
        }
        false
    }

    pub unsafe fn BuildCheckMaps(
        this: *mut Self,
        object: *mut Node,
        effect: *mut Effect,
        control: Control,
        maps: *const ZoneVector<MapRef>,
        has_deprecated_map_without_migration_target: bool,
    ) {
        let m = HeapObjectMatcher::new(object);
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let object_map =
                HeapObjectRef::map(&HeapObjectMatcher::Ref(&raw const m, (*this).broker()), (*this).broker());
            if MapRef::is_stable(&raw const object_map) {
                for map in rt::values(ZoneVector::<MapRef>::begin_const(maps), ZoneVector::<MapRef>::end_const(maps)) {
                    if ObjectRef::equals(&raw const map.base.base, object_map.base.base) {
                        CompilationDependencies::DependOnStableMap((*this).dependencies(), object_map);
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
        let mut flags = Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kNone);
        if has_migration_target {
            flags = Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kTryMigrateInstance);
        } else if has_deprecated_map_without_migration_target {
            flags = Flags::<u8, u8>::base_new_T_a7beb(check_maps_flag::kTryMigrateInstanceAndDeopt);
        }
        Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckMaps(Self::simplified(this), flags, map_set, &FeedbackSource::new()),
                object,
                *effect,
                control,
            ),
        );
    }

    pub unsafe fn BuildCheckValue(
        this: *mut Self,
        receiver: *mut Node,
        effect: *mut Effect,
        control: Control,
        value: ObjectRef,
    ) -> *mut Node {
        if ObjectRef::IsHeapObject(&raw const value) {
            let m = HeapObjectMatcher::new(receiver);
            if HeapObjectMatcher::Is(&raw const m, &HeapObjectRef::object(&ObjectRef::AsHeapObject(&raw const value))) {
                return receiver;
            }
        }
        let expected = JSGraph::ConstantNoHole_ObjectRef((*this).jsgraph(), value, (*this).broker());
        let check = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
            receiver,
            expected,
        );
        Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckIf(
                    Self::simplified(this),
                    deoptimize_reason::kWrongValue,
                    &FeedbackSource::new(),
                ),
                check,
                *effect,
                control,
            ),
        );
        expected
    }

    pub unsafe fn BuildCheckSmi(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let smi_value = Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckSmi(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        smi_value
    }

    pub unsafe fn BuildCheckNumber(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let number = Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckNumber(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        number
    }

    pub unsafe fn BuildCheckNumberFitsInt32(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Effect,
        control: Control,
        feedback_source: FeedbackSource,
    ) -> *mut Node {
        let number = Effect::op_assign(
            effect,
            TFGraph::NewNode_Node_ptr_Effect_Control(
                Self::graph(this),
                SimplifiedOperatorBuilder::CheckNumberFitsInt32(Self::simplified(this), &raw const feedback_source),
                value,
                *effect,
                control,
            ),
        );
        number
    }

    /// Returns a node with the holder for the property access described by
    /// {access_info}.
    pub unsafe fn ResolveHolder(
        this: *mut Self,
        access_info: *const PropertyAccessInfo,
        lookup_start_object: *mut Node,
    ) -> *mut Node {
        let holder = PropertyAccessInfo::holder(access_info);
        if holder.has_value() {
            return JSGraph::ConstantNoHole_ObjectRef(
                (*this).jsgraph(),
                holder.compiler_value_const_7dc3a().base.base.base,
                (*this).broker(),
            );
        }
        lookup_start_object
    }

    pub unsafe fn ConvertRepresentation(representation: Representation) -> MachineRepresentation {
        match representation.kind() {
            Representation::kSmi => machine_representation::kTaggedSigned,
            Representation::kDouble => machine_representation::kFloat64,
            Representation::kHeapObject => machine_representation::kTaggedPointer,
            Representation::kTagged => machine_representation::kTagged,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// Tries to load a constant value from a prototype object in dictionary mode
    /// and constant-folds it. Returns {} if the constant couldn't be safely
    /// retrieved.
    pub unsafe fn FoldLoadDictPrototypeConstant(
        this: *mut Self,
        access_info: *const PropertyAccessInfo,
    ) -> __Cr_optional_15d95<*mut Node> {
        let index = PropertyAccessInfo::dictionary_index(access_info);
        let value = JSObjectRef::GetOwnDictionaryProperty(
            OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(
                &mut PropertyAccessInfo::holder(access_info).compiler_op_arrow_const_649d4(),
            ),
            (*this).broker(),
            index,
            (*this).dependencies(),
        );
        if !value.to_bool() {
            return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
        }
        let range_1 = PropertyAccessInfo::lookup_start_object_maps(access_info);
        for mut map in rt::values(ZoneVector::<MapRef>::begin_const(range_1), ZoneVector::<MapRef>::end_const(range_1))
        {
            // Non-JSReceivers that passed AccessInfoFactory::ComputePropertyAccessInfo
            // must have different lookup start map.
            if !MapRef::IsJSReceiverMap(&raw const map) {
                // Perform the implicit ToObject for primitives here.
                // Implemented according to ES6 section 7.3.2 GetV (V, P).
                let constructor = NativeContextRef::GetConstructorFunction(
                    &JSHeapBroker::target_native_context((*this).broker()),
                    (*this).broker(),
                    map,
                );
                if !constructor.has_value() {
                    return __Cr_optional_15d95::<*mut Node>::__Cr_new_192e9();
                }
                map = JSFunctionRef::initial_map(
                    OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                        &mut constructor.compiler_op_arrow_const_4d239(),
                    ),
                    (*this).broker(),
                );
            }
            CompilationDependencies::DependOnConstantInDictionaryPrototypeChain(
                (*this).dependencies(),
                map,
                PropertyAccessInfo::name(access_info),
                value.compiler_value_const_89a8a(),
                property_kind::kData,
            );
        }
        __Cr_optional_15d95::<*mut Node>::__Cr_new_T_389_124fd(JSGraph::ConstantNoHole_ObjectRef(
            (*this).jsgraph(),
            value.compiler_value_const_89a8a(),
            (*this).broker(),
        ))
    }

    pub unsafe fn TryFoldLoadConstantDataField(
        this: *mut Self,
        name: NameRef,
        access_info: *const PropertyAccessInfo,
        mut lookup_start_object: *mut Node,
    ) -> *mut Node {
        if !PropertyAccessInfo::IsFastDataConstant(access_info) {
            return std::ptr::null_mut::<Node>();
        }
        // First, determine if we have a constant holder to load from.
        let mut holder = PropertyAccessInfo::holder(access_info);
        // If {access_info} has a holder, just use it.
        if !holder.has_value() {
            // Otherwise, try to match the {lookup_start_object} as a constant.
            if Node::opcode(lookup_start_object) == IrOpcode::kCheckString
                || Node::opcode(lookup_start_object) == IrOpcode::kCheckStringOrStringWrapper
            {
                // Bypassing Check inputs in order to allow constant folding.
                lookup_start_object = Node::InputAt(lookup_start_object, 0);
            }
            let m = HeapObjectMatcher::new(lookup_start_object);
            if !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(&raw const m.base)
                || !ObjectRef::IsJSObject(&HeapObjectMatcher::Ref(&raw const m, (*this).broker()).base)
            {
                return std::ptr::null_mut::<Node>();
            }
            // Let us make sure the actual map of the constant lookup_start_object is
            // among the maps in {access_info}.
            let mut lookup_start_object_map =
                HeapObjectRef::map(&HeapObjectMatcher::Ref(&raw const m, (*this).broker()), (*this).broker());
            if find_if_const_MapRef_ptr_Lambda(
                ZoneVector::<MapRef>::begin_const(PropertyAccessInfo::lookup_start_object_maps(access_info)),
                ZoneVector::<MapRef>::end_const(PropertyAccessInfo::lookup_start_object_maps(access_info)),
                PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda {
                    lookup_start_object_map: &raw mut lookup_start_object_map,
                },
            ) == ZoneVector::<MapRef>::end_const(PropertyAccessInfo::lookup_start_object_maps(access_info))
            {
                // The map of the lookup_start_object is not in the feedback, let us bail
                // out.
                return std::ptr::null_mut::<Node>();
            }
            holder = OptionalRef::<JSObjectRef>::new_JSObjectRef(ObjectRef::AsJSObject(
                &HeapObjectMatcher::Ref(&raw const m, (*this).broker()).base,
            ));
        }
        if PropertyAccessInfo::field_representation(access_info).IsDouble() {
            let mut value = JSObjectRef::GetOwnFastConstantDoubleProperty(
                OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(&mut holder.compiler_op_arrow_const_649d4()),
                (*this).broker(),
                PropertyAccessInfo::field_index(access_info),
                (*this).dependencies(),
            );
            return if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
                JSGraph::ConstantNoHole_Float64(
                    (*this).jsgraph(),
                    *__Cr_optional_15d95::<Float64>::__Cr_op_deref_67575(&raw mut value),
                )
            } else {
                std::ptr::null_mut::<Node>()
            };
        }
        let mut value = JSObjectRef::GetOwnFastConstantDataProperty(
            OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(&mut holder.compiler_op_arrow_const_649d4()),
            (*this).broker(),
            PropertyAccessInfo::field_representation(access_info),
            PropertyAccessInfo::field_index(access_info),
            (*this).dependencies(),
        );
        if value.has_value() {
            JSGraph::ConstantNoHole_ObjectRef(
                (*this).jsgraph(),
                value.compiler_op_deref_const_636c6(),
                (*this).broker(),
            )
        } else {
            std::ptr::null_mut::<Node>()
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda {
    pub lookup_start_object_map: *mut MapRef,
}

impl PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, map: MapRef) -> bool {
        ObjectRef::equals(&raw const map.base.base, (*(*this).lookup_start_object_map).base.base)
    }
}

impl PropertyAccessBuilder {
    pub unsafe fn BuildLoadDataField_Node_ptr(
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
                let mut t_1 = rt::room!(FieldAccess);
                *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                        t_1 = AccessBuilder::ForJSObjectPropertiesOrHashKnownPointer();
                        &raw const t_1
                    }),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
            }
        }
        if (*field_access).machine_type.representation() == machine_representation::kFloat64 {
            if (*this).dependencies().is_null() {
                rt::local!(storage_access, FieldAccess);
                FieldAccess::ctor(
                    storage_access,
                    kTaggedBase,
                    (*field_access).offset,
                    MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
                    OptionalRef::<MapRef>::new(),
                    Type::Any(),
                    MachineType::AnyTagged(),
                    kPointerWriteBarrier,
                    c"BuildLoadDataField".as_ptr(),
                    (*field_access).const_field_info,
                    false,
                    kExternalPointerNullTag,
                    kTrustedPointerNullTag,
                    false,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), storage_access),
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
                *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckHeapObject(Self::simplified(this)),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
                let map: *mut Node = {
                    let mut t_2 = rt::room!(FieldAccess);
                    *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                        Self::graph(this),
                        SimplifiedOperatorBuilder::LoadField(Self::simplified(this), {
                            t_2 = AccessBuilder::ForMap(
                                kMapWriteBarrier,
                                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                            );
                            &raw const t_2
                        }),
                        storage,
                        *effect,
                        *control,
                    );
                    *effect
                };
                let is_heap_number = TFGraph::NewNode_Operator_ptr_Node_ptr_T_70::<Map>(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::ReferenceEqual(Self::simplified(this)),
                    map,
                    JSGraph::HeapNumberMapConstant((*this).jsgraph()),
                );
                *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::CheckIf(
                        Self::simplified(this),
                        deoptimize_reason::kNotAHeapNumber,
                        &FeedbackSource::new(),
                    ),
                    is_heap_number,
                    *effect,
                    *control,
                );
            } else {
                rt::local!(storage_access, FieldAccess);
                FieldAccess::ctor(
                    storage_access,
                    kTaggedBase,
                    (*field_access).offset,
                    MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
                    OptionalRef::<MapRef>::new(),
                    Type::OtherInternal(),
                    MachineType::TaggedPointer(),
                    kPointerWriteBarrier,
                    c"BuildLoadDataField".as_ptr(),
                    (*field_access).const_field_info,
                    false,
                    kExternalPointerNullTag,
                    kTrustedPointerNullTag,
                    false,
                    false,
                    StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
                );
                *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                    Self::graph(this),
                    SimplifiedOperatorBuilder::LoadField(Self::simplified(this), storage_access),
                    storage,
                    *effect,
                    *control,
                );
                storage = *effect;
            }
            let mut value_field_access = AccessBuilder::ForHeapNumberValue();
            value_field_access.const_field_info = (*field_access).const_field_info;
            FieldAccess::op_assign(field_access, &raw const value_field_access);
        }
        *effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadField(Self::simplified(this), field_access),
            storage,
            *effect,
            *control,
        );
        let value = *effect;
        value
    }

    /// Builds the actual load for data-field and data-constant-field
    /// properties (without heap-object or map checks).
    pub unsafe fn BuildLoadDataField(
        this: *mut Self,
        name: NameRef,
        access_info: *const PropertyAccessInfo,
        lookup_start_object: *mut Node,
        effect: *mut *mut Node,
        control: *mut *mut Node,
    ) -> *mut Node {
        let value = Self::TryFoldLoadConstantDataField(this, name, access_info, lookup_start_object);
        if !value.is_null() {
            return value;
        }
        let field_representation = Self::ConvertRepresentation(PropertyAccessInfo::field_representation(access_info));
        let storage = Self::ResolveHolder(this, access_info, lookup_start_object);
        rt::local!(field_access, FieldAccess);
        FieldAccess::ctor(
            field_access,
            kTaggedBase,
            PropertyAccessInfo::field_index(access_info).offset(),
            MaybeHandle::<Name>::new_T_39::<Name>(NameRef::object(&raw const name)),
            OptionalRef::<MapRef>::new(),
            PropertyAccessInfo::field_type(access_info),
            MachineType::TypeForRepresentation(field_representation, true),
            kFullWriteBarrier,
            c"BuildLoadDataField".as_ptr(),
            PropertyAccessInfo::GetConstFieldInfo(access_info),
            false,
            kExternalPointerNullTag,
            kTrustedPointerNullTag,
            false,
            false,
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        if field_representation == machine_representation::kTaggedPointer
            || field_representation == machine_representation::kCompressedPointer
        {
            // Remember the map of the field value, if its map is stable. This is
            // used by the LoadElimination to eliminate map checks on the result.
            let field_map = PropertyAccessInfo::field_map(access_info);
            if field_map.has_value() {
                if MapRef::is_stable(OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(
                    &mut field_map.compiler_op_arrow_const_e229c(),
                )) {
                    CompilationDependencies::DependOnStableMap(
                        (*this).dependencies(),
                        field_map.compiler_value_const_c8d05(),
                    );
                    (*field_access).map = field_map;
                    (*field_access).type_ = Type::For(field_map.compiler_op_deref_const_071cb(), (*this).broker());
                }
            }
        }
        Self::BuildLoadDataField_Node_ptr(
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
    pub unsafe fn BuildLoadDictionaryField(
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
        let value = TFGraph::NewNode_Node_ptr_8d33(
            Self::graph(this),
            SimplifiedOperatorBuilder::LoadDictionaryField(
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessBuilder {
    pub jsgraph_: *mut JSGraph,
    pub broker_: *mut JSHeapBroker,
}

impl PropertyAccessBuilder {
    #[inline]
    pub unsafe fn new(jsgraph: *mut JSGraph, broker: *mut JSHeapBroker) -> Self {
        Self { jsgraph_: jsgraph, broker_: broker }
    }

    #[inline]
    pub unsafe fn jsgraph(self) -> *mut JSGraph { self.jsgraph_ }

    #[inline]
    pub unsafe fn broker(self) -> *mut JSHeapBroker { self.broker_ }

    #[inline]
    pub unsafe fn dependencies(self) -> *mut CompilationDependencies { JSHeapBroker::dependencies(self.broker_) }
}
