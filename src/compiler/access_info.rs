// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-info.cc, src/compiler/access-info.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::{Maybe, just_copy, nothing};
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{NULLOPT, OptionalElementAccessInfo, __optional_destruct_base, __optional_storage_base};
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_7, BitField};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq_3, unreachable};
use crate::src::common::globals::{ACQUIRE_LOAD, RELAXED_LOAD, WhereToStart};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, CompilationDependency};
use crate::src::compiler::heap_refs::{
    AccessMode, CellRef, JSObjectRef, MapRef, NameRef, ObjectRef, OptionalJSObjectRef, OptionalMapRef, OptionalNameRef,
    OptionalObjectRef, eq_object_ref, is_any_store, is_defining_store, ne,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MapUpdaterGuardIfNeeded, try_make_ref, try_make_ref_handle, try_make_ref_handle_object,
};
use crate::src::compiler::operator::OpShl;
use crate::src::compiler::processed_feedback::ElementAccessFeedback;
use crate::src::compiler::simplified_operator::ConstFieldInfo;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::ic::call_optimization::{CallOptimization, HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind};
use crate::src::numbers::conversions::is_special_index_with_access_guard;
use crate::src::objects::casting::{CastTraitsImpl, cast, try_cast, try_cast_tagged_union};
use crate::src::objects::cell::Cell;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseNameDictionaryShape, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, is_double_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
    is_more_general_elements_kind_transition, is_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::{FieldType, is_class, is_none};
use crate::src::objects::hash_table::HashTable;
use crate::src::objects::heap_object::{is_accessor_pair, is_js_function};
use crate::src::objects::instance_type::is_wasm_object;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::literal_objects::PrototypeSharedClosureInfo;
use crate::src::objects::map::is_boolean_map;
use crate::src::objects::module::{JSModuleNamespace, ModuleStatus};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsJSFunction, CastTraitsWasmExportedFunctionData, Object, is_custom_elements_receiver_instance_type,
    is_special_receiver_instance_type,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::property_details::{
    DONT_ENUM, NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind,
    PropertyLocation, Representation,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::SharedStringAccessGuardIfNeeded;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{Union, Union3};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_objects::WasmExportedFunctionData;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::compiler::heap_refs::HeapObjectRef};

/// This class encapsulates all information required to access a certain element.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessInfo {
    pub elements_kind: ElementsKind,
    pub string_keys: bool,
    pub lookup_start_object_maps: ZoneVector<MapRef>,
    pub transition_sources: ZoneVector<MapRef>,
    pub accessor: OptionalObjectRef,
    pub target: OptionalObjectRef,
}

impl ElementAccessInfo {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().elements_kind = other.elements_kind;
        self.m().string_keys = other.string_keys;
        self.lookup_start_object_maps.construct_copy(other.lookup_start_object_maps.p());
        self.transition_sources.construct_copy(other.transition_sources.p());
        self.m().accessor = other.accessor;
        self.m().target = other.target;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().elements_kind = other.elements_kind;
        self.m().string_keys = other.string_keys;
        self.lookup_start_object_maps.construct_move(other.lookup_start_object_maps.p());
        self.transition_sources.construct_move(other.transition_sources.p());
        self.m().accessor = other.accessor;
        self.m().target = other.target;
    }

    #[inline]
    pub unsafe fn elements_kind(&self) -> ElementsKind { self.elements_kind }

    #[inline]
    pub unsafe fn lookup_start_object_maps(&self) -> Ptr<ZoneVector<MapRef>> { self.lookup_start_object_maps.p() }

    #[inline]
    pub unsafe fn transition_sources(&self) -> Ptr<ZoneVector<MapRef>> { self.transition_sources.p() }

    #[inline]
    pub unsafe fn add_transition_source(&self, map: MapRef) {
        check_eq_3!(self.lookup_start_object_maps.size(), 1, c"lookup_start_object_maps_.size() == 1");
        check!(!self.is_proxy_on_prototype(), c"!is_proxy_on_prototype()");
        self.transition_sources.push_back_copy(map.p());
    }

    /// Indicates whether this {ElementAccessInfo} is for the standard case
    /// where elements are directly on the receiver, or the special case where
    /// Proxy traps found on the prototype chain are handling the access.
    #[inline]
    pub unsafe fn is_proxy_on_prototype(&self) -> bool {
        // Either both of {accessor} and {target} must be present, or neither.
        // DCHECK_EQ(accessor.has_value(), target.has_value());
        // DCHECK_IMPLIES(!accessor.has_value(), !string_keys);
        self.accessor.has_value()
    }

    /// Only for Proxy-on-Prototype mode: records whether the Proxy trap expects
    /// string keys or integer keys.
    #[inline]
    pub unsafe fn string_keys(&self) -> bool { self.string_keys }

    #[inline]
    pub unsafe fn accessor(&self) -> OptionalObjectRef { self.accessor }

    #[inline]
    pub unsafe fn target(&self) -> OptionalObjectRef { self.target }
}

/// This class encapsulates all information required to access a certain
/// object property, either on the object itself or on the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessInfo {
    /// Members used for fast and dictionary mode holders:
    pub kind: PropertyAccessInfoKind,
    pub lookup_start_object_maps: ZoneVector<MapRef>,
    pub constant: OptionalObjectRef,
    pub holder: OptionalJSObjectRef,
    pub api_holder: OptionalJSObjectRef,
    /// Members only used for fast mode holders:
    pub unrecorded_dependencies: ZoneVector<Ptr<CompilationDependency>>,
    pub transition_map: OptionalMapRef,
    pub field_index: FieldIndex,
    pub field_representation: Representation,
    pub field_type: Type,
    pub field_owner_map: OptionalMapRef,
    pub field_map: OptionalMapRef,
    /// Members only used for dictionary mode holders:
    pub dictionary_index: InternalIndex,
    pub name: OptionalNameRef,
    /// Members only used for TypedArrayLength:
    pub elements_kind: ElementsKind,
}

impl PropertyAccessInfo {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().kind = other.kind;
        self.lookup_start_object_maps.construct_copy(other.lookup_start_object_maps.p());
        self.m().constant = other.constant;
        self.m().holder = other.holder;
        self.m().api_holder = other.api_holder;
        self.unrecorded_dependencies.construct_copy(other.unrecorded_dependencies.p());
        self.m().transition_map = other.transition_map;
        self.m().field_index = other.field_index;
        self.m().field_representation = other.field_representation;
        self.m().field_type = other.field_type;
        self.m().field_owner_map = other.field_owner_map;
        self.m().field_map = other.field_map;
        self.m().dictionary_index = other.dictionary_index;
        self.m().name = other.name;
        self.m().elements_kind = other.elements_kind;
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().kind = other.kind;
        self.lookup_start_object_maps.construct_move(other.lookup_start_object_maps.p());
        self.m().constant = other.constant;
        self.m().holder = other.holder;
        self.m().api_holder = other.api_holder;
        self.unrecorded_dependencies.construct_move(other.unrecorded_dependencies.p());
        self.m().transition_map = other.transition_map;
        self.m().field_index = other.field_index;
        self.m().field_representation = other.field_representation;
        self.m().field_type = other.field_type;
        self.m().field_owner_map = other.field_owner_map;
        self.m().field_map = other.field_map;
        self.m().dictionary_index = other.dictionary_index;
        self.m().name = other.name;
        self.m().elements_kind = other.elements_kind;
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().kind = other.kind;
        self.lookup_start_object_maps.assign_other(other.lookup_start_object_maps.p());
        self.m().constant = other.constant;
        self.m().holder = other.holder;
        self.m().api_holder = other.api_holder;
        self.unrecorded_dependencies.assign_other(other.unrecorded_dependencies.p());
        self.m().transition_map = other.transition_map;
        self.m().field_index = other.field_index;
        self.m().field_representation = other.field_representation;
        self.m().field_type = other.field_type;
        self.m().field_owner_map = other.field_owner_map;
        self.m().field_map = other.field_map;
        self.m().dictionary_index = other.dictionary_index;
        self.m().name = other.name;
        self.m().elements_kind = other.elements_kind;
        self.p()
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyAccessInfoKind {
    Invalid,
    NotFound,
    DataField,
    FastDataConstant,
    DictionaryDataField,
    DictionaryProtoDataConstant,
    FastAccessorConstant,
    DictionaryProtoAccessorConstant,
    ModuleExport,
    StringLength,
    StringWrapperLength,
    TypedArrayLength,
}

impl PropertyAccessInfo {
    #[inline]
    pub unsafe fn is_invalid(&self) -> bool { matches!(self.kind(), PropertyAccessInfoKind::Invalid) }

    #[inline]
    pub unsafe fn is_not_found(&self) -> bool { matches!(self.kind(), PropertyAccessInfoKind::NotFound) }

    #[inline]
    pub unsafe fn is_fast_data_constant(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::FastDataConstant)
    }

    #[inline]
    pub unsafe fn is_fast_accessor_constant(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::FastAccessorConstant)
    }

    #[inline]
    pub unsafe fn is_module_export(&self) -> bool { matches!(self.kind(), PropertyAccessInfoKind::ModuleExport) }

    #[inline]
    pub unsafe fn is_string_length(&self) -> bool { matches!(self.kind(), PropertyAccessInfoKind::StringLength) }

    #[inline]
    pub unsafe fn is_string_wrapper_length(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::StringWrapperLength)
    }

    #[inline]
    pub unsafe fn is_typed_array_length(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::TypedArrayLength)
    }

    #[inline]
    pub unsafe fn is_dictionary_data_field(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::DictionaryDataField)
    }

    #[inline]
    pub unsafe fn is_dictionary_proto_data_constant(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::DictionaryProtoDataConstant)
    }

    #[inline]
    pub unsafe fn is_dictionary_proto_accessor_constant(&self) -> bool {
        matches!(self.kind(), PropertyAccessInfoKind::DictionaryProtoAccessorConstant)
    }

    #[inline]
    pub unsafe fn has_transition_map(&self) -> bool { self.transition_map().has_value() }

    #[inline]
    pub unsafe fn has_dictionary_holder(&self) -> bool {
        matches!(
            self.kind,
            PropertyAccessInfoKind::DictionaryDataField
                | PropertyAccessInfoKind::DictionaryProtoDataConstant
                | PropertyAccessInfoKind::DictionaryProtoAccessorConstant
        )
    }

    #[inline]
    pub unsafe fn kind(&self) -> PropertyAccessInfoKind { self.kind }

    /// The object where the property definition was found.
    #[inline]
    pub unsafe fn holder(&self) -> OptionalJSObjectRef {
        // TODO(neis): There was a CHECK here that tries to protect against
        // using the access info without recording its dependencies first.
        // Find a more suitable place for it.
        self.holder
    }

    #[inline]
    // DCHECK(!has_dictionary_holder());
    pub unsafe fn transition_map(&self) -> OptionalMapRef { self.transition_map }

    #[inline]
    // DCHECK_IMPLIES(constant.has_value(), is_module_export() || is_fast_accessor_constant() ||
    //     is_dictionary_proto_accessor_constant());
    pub unsafe fn constant(&self) -> OptionalObjectRef { self.constant }

    #[inline]
    // DCHECK(!has_dictionary_holder());
    pub unsafe fn field_index(&self) -> FieldIndex { self.field_index }

    #[inline]
    // DCHECK(!has_dictionary_holder());
    pub unsafe fn field_type(&self) -> Type { self.field_type }

    #[inline]
    // DCHECK(!has_dictionary_holder());
    pub unsafe fn field_representation(&self) -> Representation { self.field_representation }

    #[inline]
    // DCHECK(!has_dictionary_holder());
    pub unsafe fn field_map(&self) -> OptionalMapRef { self.field_map }

    #[inline]
    pub unsafe fn lookup_start_object_maps(&self) -> Ptr<ZoneVector<MapRef>> { self.lookup_start_object_maps.p() }

    #[inline]
    // DCHECK(has_dictionary_holder());
    pub unsafe fn dictionary_index(&self) -> InternalIndex { self.dictionary_index }

    #[inline]
    // DCHECK(has_dictionary_holder());
    pub unsafe fn name(&self) -> NameRef { self.name.value() }

    #[inline]
    pub unsafe fn set_elements_kind(&self, elements_kind: ElementsKind) { self.m().elements_kind = elements_kind; }

    #[inline]
    pub unsafe fn elements_kind(&self) -> ElementsKind { self.elements_kind }
}

/// Factory class for {ElementAccessInfo}s and {PropertyAccessInfo}s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessInfoFactory {
    pub broker: Ptr<JSHeapBroker>,
    pub type_cache: Ptr<TypeCache>,
    pub zone: Ptr<Zone>,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessInfoFactoryKeyType {
    String,
    Index,
}

impl AccessInfoFactory {
    #[inline]
    pub unsafe fn invalid(&self, ret: Ptr<PropertyAccessInfo>) { PropertyAccessInfo::invalid(ret, self.zone()); }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

pub unsafe fn can_inline_property_access(map: MapRef, access_mode: AccessMode) -> bool {
    // We can inline property access to prototypes of all primitives, except
    // the special Oddball ones that have no wrapper counterparts (i.e. Null,
    // Undefined and TheHole).
    // We can only inline accesses to dictionary mode holders if the access is a
    // load and the holder is a prototype. The latter ensures a 1:1
    // relationship between the map and the object (and therefore the property
    // dictionary).
    const { assert!(instance_types::ODDBALL_TYPE as i32 == instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE as i32) };
    if is_boolean_map(map.object().deref()) {
        return true;
    }
    if map.instance_type() < instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE {
        return true;
    }
    if map.is_js_object_map() {
        if map.is_dictionary_map() {
            if !false {
                return false;
            }
            return matches!(access_mode, AccessMode::Load) && map.is_prototype_map();
        }
        // TODO(verwaest): Allowlist contexts to which we have access.
        return !map.has_named_interceptor() && !map.is_access_check_needed();
    }
    if map.is_any_wasm_object_map() {
        rt::dcheck!(!map.has_named_interceptor());
        rt::dcheck!(!map.is_access_check_needed());
        // Accesses to Wasm objects all go through the prototype chain, but
        // we can't express that in this helper function.
        return true;
    }
    false
}

pub unsafe fn print_access_mode(os: Ptr<ostream>, access_mode: AccessMode) -> Ptr<ostream> {
    match access_mode {
        AccessMode::Load => print_str(os, c"Load".p()),
        AccessMode::Store => print_str(os, c"Store".p()),
        AccessMode::StoreInLiteral => print_str(os, c"StoreInLiteral".p()),
        AccessMode::Has => print_str(os, c"Has".p()),
        AccessMode::Define => print_str(os, c"Define".p()),
    }
}

rt::forward!(Ptr<ostream> as OpShl<AccessMode>: op_shl(os: Self, access_mode: AccessMode) -> Self = print_access_mode);

impl ElementAccessInfo {
    pub unsafe fn construct(
        &self,
        lookup_start_object_maps: Ptr<ZoneVector<MapRef>>,
        elements_kind: ElementsKind,
        zone: Ptr<Zone>,
    ) {
        self.m().elements_kind = elements_kind;
        self.m().string_keys = false;
        self.lookup_start_object_maps.construct_copy(lookup_start_object_maps);
        self.m().transition_sources = ZoneVector::<MapRef>::new(zone);
        self.m().accessor = OptionalObjectRef::new();
        self.m().target = OptionalObjectRef::new();
        check!(!lookup_start_object_maps.empty(), c"!lookup_start_object_maps.empty()");
    }

    /// For Proxy-on-Prototype mode.
    pub unsafe fn construct_with_map(
        &self,
        map: MapRef,
        accessor: ObjectRef,
        target: ObjectRef,
        string_keys: bool,
        zone: Ptr<Zone>,
    ) {
        self.m().elements_kind = ElementsKind::NO_ELEMENTS;
        self.m().string_keys = string_keys;
        self.m().lookup_start_object_maps = ZoneVector::with_list(initializer_list::of(&[map]), zone);
        self.m().transition_sources = ZoneVector::<MapRef>::new(zone);
        self.m().accessor = OptionalObjectRef::from_ref_object_ref(accessor);
        self.m().target = OptionalObjectRef::from_ref_object_ref(target);
        rt::dcheck!(self.is_proxy_on_prototype());
    }
}

impl PropertyAccessInfo {
    pub unsafe fn invalid(ret: Ptr<Self>, zone: Ptr<Zone>) { ret.construct(zone); }

    pub unsafe fn not_found(ret: Ptr<Self>, zone: Ptr<Zone>, receiver_map: MapRef, holder: OptionalJSObjectRef) {
        ret.construct_with_kind(
            zone,
            PropertyAccessInfoKind::NotFound,
            holder,
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn data_field(
        ret: Ptr<Self>,
        broker: Ptr<JSHeapBroker>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        dependencies: Ptr<ZoneVector<Ptr<CompilationDependency>>>,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalMapRef,
        holder: OptionalJSObjectRef,
        transition_map: OptionalMapRef,
    ) {
        rt::dcheck!(!field_representation.is_none());
        // DCHECK_IMPLIES(field_representation.is_double(), HasFieldRepresentationDependenciesOnMap(dependencies,
        //     transition_map.has_value() ? transition_map->object() : holder.has_value() ?
        //     holder->map(broker).object() : receiver_map.object()));
        ret.construct_with_kind_and_kind(
            PropertyAccessInfoKind::DataField,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
            dependencies,
        );
    }

    pub unsafe fn fast_data_constant(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        dependencies: Ptr<ZoneVector<Ptr<CompilationDependency>>>,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalMapRef,
        holder: OptionalJSObjectRef,
        transition_map: OptionalMapRef,
    ) {
        rt::dcheck!(!field_representation.is_none());
        ret.construct_with_kind_and_kind(
            PropertyAccessInfoKind::FastDataConstant,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
            dependencies,
        );
    }

    pub unsafe fn fast_accessor_constant(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        holder: OptionalJSObjectRef,
        constant: OptionalObjectRef,
        api_holder: OptionalJSObjectRef,
    ) {
        // name
        ret.construct_with_kind_and_constant(
            zone,
            PropertyAccessInfoKind::FastAccessorConstant,
            holder,
            constant,
            api_holder,
            OptionalNameRef::new(),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn module_export(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        cell: CellRef,
        holder: OptionalJSObjectRef,
    ) {
        // constant
        // api_holder
        // name
        ret.construct_with_kind_and_constant(
            zone,
            PropertyAccessInfoKind::ModuleExport,
            holder,
            OptionalObjectRef::from_ref_cell_ref(cell),
            OptionalJSObjectRef::new(),
            OptionalNameRef::new(),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn string_length(ret: Ptr<Self>, zone: Ptr<Zone>, receiver_map: MapRef) {
        ret.construct_with_kind(
            zone,
            PropertyAccessInfoKind::StringLength,
            OptionalJSObjectRef::new(),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn string_wrapper_length(ret: Ptr<Self>, zone: Ptr<Zone>, receiver_map: MapRef) {
        ret.construct_with_kind(
            zone,
            PropertyAccessInfoKind::StringWrapperLength,
            OptionalJSObjectRef::new(),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn typed_array_length(ret: Ptr<Self>, zone: Ptr<Zone>, receiver_map: MapRef) {
        ret.construct_with_kind(
            zone,
            PropertyAccessInfoKind::TypedArrayLength,
            OptionalJSObjectRef::new(),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
        ret.set_elements_kind(receiver_map.elements_kind());
    }

    pub unsafe fn dictionary_data_field(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        holder: OptionalJSObjectRef,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        ret.construct_with_kind_and_dictionary_index(
            zone,
            PropertyAccessInfoKind::DictionaryDataField,
            holder,
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn dictionary_proto_data_constant(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        holder: JSObjectRef,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        ret.construct_with_kind_and_dictionary_index(
            zone,
            PropertyAccessInfoKind::DictionaryProtoDataConstant,
            OptionalJSObjectRef::from_ref_js_object_ref(holder),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn dictionary_proto_accessor_constant(
        ret: Ptr<Self>,
        zone: Ptr<Zone>,
        receiver_map: MapRef,
        holder: OptionalJSObjectRef,
        constant: ObjectRef,
        api_holder: OptionalJSObjectRef,
        property_name: NameRef,
    ) {
        ret.construct_with_kind_and_constant(
            zone,
            PropertyAccessInfoKind::DictionaryProtoAccessorConstant,
            holder,
            OptionalObjectRef::from_ref_object_ref(constant),
            api_holder,
            OptionalNameRef::from_ref_name_ref(property_name),
            Ptr::to(&mut ZoneVector::with_list(initializer_list::of(&[receiver_map]), zone)),
        );
    }

    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().kind = PropertyAccessInfoKind::Invalid;
        self.m().lookup_start_object_maps = ZoneVector::<MapRef>::new(zone);
        self.m().constant = OptionalObjectRef::new();
        self.m().holder = OptionalJSObjectRef::new();
        self.m().api_holder = OptionalJSObjectRef::new();
        self.m().unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(zone);
        self.m().transition_map = OptionalMapRef::new();
        self.m().field_index = FieldIndex::new();
        self.m().field_representation = Representation::none();
        self.m().field_type = Type::none();
        self.m().field_owner_map = OptionalMapRef::new();
        self.m().field_map = OptionalMapRef::new();
        self.m().dictionary_index = InternalIndex::not_found();
        self.m().name = OptionalNameRef::new();
    }

    pub unsafe fn construct_with_kind(
        &self,
        zone: Ptr<Zone>,
        kind: PropertyAccessInfoKind,
        holder: OptionalJSObjectRef,
        lookup_start_object_maps: Ptr<ZoneVector<MapRef>>,
    ) {
        self.m().kind = kind;
        self.lookup_start_object_maps.construct_copy(lookup_start_object_maps);
        self.m().constant = OptionalObjectRef::new();
        self.m().holder = holder;
        self.m().api_holder = OptionalJSObjectRef::new();
        self.m().unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(zone);
        self.m().transition_map = OptionalMapRef::new();
        self.m().field_index = FieldIndex::new();
        self.m().field_representation = Representation::none();
        self.m().field_type = Type::none();
        self.m().field_owner_map = OptionalMapRef::new();
        self.m().field_map = OptionalMapRef::new();
        self.m().dictionary_index = InternalIndex::not_found();
        self.m().name = OptionalNameRef::new();
    }

    pub unsafe fn construct_with_kind_and_constant(
        &self,
        zone: Ptr<Zone>,
        kind: PropertyAccessInfoKind,
        holder: OptionalJSObjectRef,
        constant: OptionalObjectRef,
        api_holder: OptionalJSObjectRef,
        name: OptionalNameRef,
        lookup_start_object_maps: Ptr<ZoneVector<MapRef>>,
    ) {
        self.m().kind = kind;
        self.lookup_start_object_maps.construct_copy(lookup_start_object_maps);
        self.m().constant = constant;
        self.m().holder = holder;
        self.m().api_holder = api_holder;
        self.m().unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(zone);
        self.m().transition_map = OptionalMapRef::new();
        self.m().field_index = FieldIndex::new();
        self.m().field_representation = Representation::none();
        self.m().field_type = Type::any();
        self.m().field_owner_map = OptionalMapRef::new();
        self.m().field_map = OptionalMapRef::new();
        self.m().dictionary_index = InternalIndex::not_found();
        self.m().name = name;
        // DCHECK_IMPLIES(kind == DictionaryProtoAccessorConstant, name.has_value());
    }

    pub unsafe fn construct_with_kind_and_kind(
        &self,
        kind: PropertyAccessInfoKind,
        holder: OptionalJSObjectRef,
        transition_map: OptionalMapRef,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalMapRef,
        lookup_start_object_maps: Ptr<ZoneVector<MapRef>>,
        unrecorded_dependencies: Ptr<ZoneVector<Ptr<CompilationDependency>>>,
    ) {
        self.m().kind = kind;
        self.lookup_start_object_maps.construct_copy(lookup_start_object_maps);
        self.m().constant = OptionalObjectRef::new();
        self.m().holder = holder;
        self.m().api_holder = OptionalJSObjectRef::new();
        self.unrecorded_dependencies.construct_move(unrecorded_dependencies);
        self.m().transition_map = transition_map;
        self.m().field_index = field_index;
        self.m().field_representation = field_representation;
        self.m().field_type = field_type;
        self.m().field_owner_map = OptionalMapRef::from_ref_map_ref(field_owner_map);
        self.m().field_map = field_map;
        self.m().dictionary_index = InternalIndex::not_found();
        self.m().name = OptionalNameRef::new();
        // DCHECK_IMPLIES(transition_map.has_value(), field_owner_map.equals(transition_map.value()));
    }

    pub unsafe fn construct_with_kind_and_dictionary_index(
        &self,
        zone: Ptr<Zone>,
        kind: PropertyAccessInfoKind,
        holder: OptionalJSObjectRef,
        lookup_start_object_maps: Ptr<ZoneVector<MapRef>>,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        self.m().kind = kind;
        self.lookup_start_object_maps.construct_copy(lookup_start_object_maps);
        self.m().constant = OptionalObjectRef::new();
        self.m().holder = holder;
        self.m().api_holder = OptionalJSObjectRef::new();
        self.m().unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(zone);
        self.m().transition_map = OptionalMapRef::new();
        self.m().field_index = FieldIndex::new();
        self.m().field_representation = Representation::none();
        self.m().field_type = Type::any();
        self.m().field_owner_map = OptionalMapRef::new();
        self.m().field_map = OptionalMapRef::new();
        self.m().dictionary_index = dictionary_index;
        self.m().name = OptionalNameRef::from_ref_name_ref(name);
    }
}

pub unsafe fn optional_ref_equals_js_object_ref(lhs: OptionalJSObjectRef, rhs: OptionalJSObjectRef) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    Ptr::to(&mut lhs.arrow()).arrow().equals(rhs.value().base.base.base)
}

pub unsafe fn optional_ref_equals_map_ref(lhs: OptionalMapRef, rhs: OptionalMapRef) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    Ptr::to(&mut lhs.arrow()).arrow().equals(rhs.value().base.base)
}

pub unsafe fn optional_ref_equals_object_ref(lhs: OptionalObjectRef, rhs: OptionalObjectRef) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    Ptr::to(&mut lhs.arrow_object_ref()).arrow().equals(rhs.value_object_ref())
}

pub unsafe fn append_vector<T: Copy>(dst: Ptr<ZoneVector<T>>, src: Ptr<ZoneVector<T>>) {
    dst.insert(dst.end_mut(), src.begin(), src.end());
}

impl PropertyAccessInfo {
    pub unsafe fn merge(&self, that: Ptr<Self>, access_mode: AccessMode, zone: Ptr<Zone>) -> bool {
        if self.kind != that.kind {
            return false;
        }
        if !optional_ref_equals_js_object_ref(self.holder, that.holder) {
            return false;
        }
        match self.kind {
            // DCHECK_EQ(that->kind, Invalid);
            PropertyAccessInfoKind::Invalid => true,
            PropertyAccessInfoKind::DataField | PropertyAccessInfoKind::FastDataConstant => {
                // Check if we actually access the same field (we use the
                // get_field_access_stub_key method here just like the ICs do
                // since that way we only compare the relevant bits of the
                // field indices).
                if self.field_index.get_field_access_stub_key() != that.field_index.get_field_access_stub_key() {
                    return false;
                }
                match access_mode {
                    AccessMode::Has | AccessMode::Load => {
                        if !self.field_representation.equals(that.field_representation) {
                            if self.field_representation.is_double() || that.field_representation.is_double() {
                                return false;
                            }
                            self.m().field_representation = Representation::tagged();
                        }
                        if !optional_ref_equals_map_ref(self.field_map, that.field_map) {
                            self.m().field_map = OptionalMapRef::new();
                        }
                    }
                    AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => {
                        // For stores, the field map and field representation information
                        // must match exactly, otherwise we cannot merge the stores. We
                        // also need to make sure that in case of transitioning stores,
                        // the transition targets match.
                        if !optional_ref_equals_map_ref(self.field_map, that.field_map)
                            || !self.field_representation.equals(that.field_representation)
                            || !optional_ref_equals_map_ref(self.transition_map, that.transition_map)
                        {
                            return false;
                        }
                    }
                }
                self.m().field_type = Type::union_(self.field_type, that.field_type, zone);
                append_vector(self.lookup_start_object_maps.p(), that.lookup_start_object_maps.p());
                append_vector(self.unrecorded_dependencies.p(), that.unrecorded_dependencies.p());
                true
            }
            PropertyAccessInfoKind::DictionaryProtoAccessorConstant | PropertyAccessInfoKind::FastAccessorConstant => {
                // Check if we actually access the same constant.
                if !optional_ref_equals_object_ref(self.constant, that.constant) {
                    return false;
                }
                // DCHECK(unrecorded_dependencies.empty());
                // DCHECK(that->unrecorded_dependencies.empty());
                append_vector(self.lookup_start_object_maps.p(), that.lookup_start_object_maps.p());
                true
            }
            PropertyAccessInfoKind::DictionaryProtoDataConstant => {
                rt::dcheck!(matches!(access_mode, AccessMode::Load));
                if self.dictionary_index.ne(that.dictionary_index) {
                    return false;
                }
                append_vector(self.lookup_start_object_maps.p(), that.lookup_start_object_maps.p());
                true
            }
            PropertyAccessInfoKind::DictionaryDataField => {
                rt::dcheck!(matches!(access_mode, AccessMode::Load));
                if self.dictionary_index.ne(that.dictionary_index) {
                    return false;
                }
                append_vector(self.lookup_start_object_maps.p(), that.lookup_start_object_maps.p());
                true
            }
            PropertyAccessInfoKind::NotFound
            | PropertyAccessInfoKind::StringLength
            | PropertyAccessInfoKind::StringWrapperLength => {
                // DCHECK(unrecorded_dependencies.empty());
                // DCHECK(that->unrecorded_dependencies.empty());
                append_vector(self.lookup_start_object_maps.p(), that.lookup_start_object_maps.p());
                true
            }
            // DCHECK_EQ(lookup_start_object_maps.size(), 1);
            // DCHECK_EQ(that->lookup_start_object_maps.size(), 1);
            PropertyAccessInfoKind::TypedArrayLength => eq_object_ref(
                self.lookup_start_object_maps.index_mut(0).base.base,
                that.lookup_start_object_maps.index(0).base.base,
            ),
            PropertyAccessInfoKind::ModuleExport => false,
        }
    }

    pub unsafe fn get_const_field_info(&self) -> ConstFieldInfo {
        if self.is_fast_data_constant() {
            ConstFieldInfo::with_owner_map(self.field_owner_map.deref())
        } else {
            ConstFieldInfo::none()
        }
    }
}

impl AccessInfoFactory {
    pub unsafe fn construct(&self, broker: Ptr<JSHeapBroker>, zone: Ptr<Zone>) {
        self.m().broker = broker;
        self.m().type_cache = TypeCache::get();
        self.m().zone = zone;
    }

    pub unsafe fn object_may_have_elements(&self, obj: JSObjectRef, map: MapRef) -> bool {
        if is_custom_elements_receiver_instance_type(map.instance_type()) {
            return true;
        }
        // Ruled out by non-"custom elements" receiver type:
        rt::dcheck!(!map.has_indexed_interceptor());
        if map.is_extensible() {
            return true;
        }
        // When the map is not extensible (as we just checked), an empty elements
        // array will always remain empty.
        let elements = obj.elements(self.broker(), RELAXED_LOAD);
        if !elements.has_value() {
            return true;
        }
        ne(elements.value().base.base, self.broker().empty_fixed_array().base.base.base)
            && ne(elements.value().base.base, self.broker().empty_slow_element_dictionary().base)
    }

    pub unsafe fn object_may_have_own_properties(&self, obj: JSObjectRef, map: MapRef) -> bool {
        if is_special_receiver_instance_type(map.instance_type()) {
            return true;
        }
        // Ruled out by non-"special" receiver type:
        rt::dcheck!(!map.has_named_interceptor());
        if map.is_extensible() {
            return true;
        }
        // When the map is not extensible (as we just checked), an empty property
        // backing store will always remain empty.
        if map.is_dictionary_map() {
            let dict = obj.object().property_dictionary();
            dict.number_of_elements() > 0
        } else {
            map.number_of_own_descriptors() > 0
        }
    }

    /// Determines whether the given {obj}, which is the "target" of a Proxy,
    /// meets the requirements for inlining the get/set traps of that Proxy.
    /// Specifically, consider steps 8 and 9 of
    /// https://tc39.es/ecma262/#sec-proxy-object-internal-methods-and-internal-slots-get-p-receiver
    ///
    ///   8. Let targetDesc be ? target.[[GetOwnProperty]](P).
    ///   9. If targetDesc is not undefined and targetDesc.[[Configurable]] is
    ///      false, then...
    ///
    /// Since this is a fast path, we don't want to spend time on these checks or
    /// even emit code to perform them, so we require a target for which we can
    /// statically prove that *any* [[GetOwnProperty]] lookup will return undefined.
    pub unsafe fn object_is_suitable_proxy_target(&self, key_type: AccessInfoFactoryKeyType, obj: JSObjectRef) -> bool {
        let map = obj.map(self.broker());
        // If the object is empty and frozen, it is statically guaranteed to remain
        // that way, satisfying the fast path's requirements.
        if !self.object_may_have_elements(obj, map)
            && (matches!(key_type, AccessInfoFactoryKeyType::Index) || !self.object_may_have_own_properties(obj, map))
        {
            return true;
        }
        // Some use cases can't use frozen targets because that limits the flexibility
        // of other Proxy traps. So we also support objects where we can register
        // sufficient code dependencies to get a deopt if the object gains elements.
        //
        // For now, we support ordinary objects that are currently empty, have a
        // stable map, and have fast elements (which are always configurable and
        // writable) by installing a dependency on their map stability. Adding
        // properties or elements with non-default attributes would cause a map
        // transition and loss of stability.
        if !is_custom_elements_receiver_instance_type(map.instance_type())
            && map.is_stable()
            && map.number_of_own_descriptors() == 0
            && is_fast_elements_kind(map.elements_kind())
        {
            rt::dcheck!(!is_special_receiver_instance_type(map.instance_type()));
            rt::dcheck!(!map.is_dictionary_map());
            self.dependencies().depend_on_stable_map(map);
            return true;
        }
        // TODO(jkummerow): Instead of requiring "NumberOfOwnDescriptors() == 0" as
        // above, we could also allow stable maps where all fields are configurable.
        //
        // If there is a use case for it, we could also easily support the pristine
        // Array.prototype or Object.prototype when key_type == kIndex by depending
        // on the NoElementsProtector.

        // This target object is not (yet?) supported.
        false
    }

    pub unsafe fn compute_element_access_info(
        &self,
        ret: Ptr<OptionalElementAccessInfo>,
        map: MapRef,
        access_mode: AccessMode,
    ) {
        if map.can_inline_element_access() {
            {
                rt::local!(t, ElementAccessInfo);
                let mut t_2 = rt::room!([MapRef; 1]);
                let mut t_3 = rt::room!(ZoneVector<MapRef>);
                ret.construct_from_value({
                    t.construct(
                        {
                            t_2 = [map];
                            t_3 = ZoneVector::with_list(initializer_list::<MapRef>::of(t_2.p().raw()), self.zone());
                            t_3.p()
                        },
                        map.elements_kind(),
                        self.zone(),
                    );
                    t
                });
            }
            return;
        }
        if map.is_any_wasm_object_map() && matches!(access_mode, AccessMode::Load | AccessMode::Store) {
            // See if there is a Proxy on the prototype chain that will handle
            // element accesses.
            let mut prototype = map.prototype(self.broker());
            let mut prototypes_may_have_properties = false;
            loop {
                if prototype.is_null() {
                    *ret.m() = OptionalElementAccessInfo::new();
                    return;
                }
                let proto_map = prototype.map(self.broker());
                if proto_map.is_access_check_needed() {
                    *ret.m() = OptionalElementAccessInfo::new();
                    return;
                }
                if proto_map.is_js_object_map() {
                    // Any regular prototypes on the chain must be guaranteed not to have
                    // or later acquire any elements. We need to require this for both
                    // indexed and named mode.
                    if self.object_may_have_elements(prototype.as_js_object(), proto_map) {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    // If the Proxy trap we'll find later (see reads of
                    // {prototypes_may_have_properties}) supports named properties, we'll
                    // need to know whether prototypes contained any named properties.
                    prototypes_may_have_properties = prototypes_may_have_properties
                        || self.object_may_have_own_properties(prototype.as_js_object(), proto_map);
                    // This prototype is okay. Continue walking the chain.
                    prototype = proto_map.prototype(self.broker());
                    continue;
                }
                if proto_map.is_js_proxy_map() {
                    let proxy = prototype.as_js_proxy();
                    if proxy.is_revocable() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    // Check the "handler". We do this first because the specific trap
                    // function we find determines what to require from the "target".
                    let maybe_handler = proxy.get_handler(self.broker());
                    if !maybe_handler.has_value() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    if !Ptr::to(&mut maybe_handler.arrow_object_ref()).arrow().is_js_object() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let handler = maybe_handler.value_object_ref().as_js_object();
                    let handler_map = handler.map(self.broker());
                    // We could implement support for dictionary-mode or unstable handlers,
                    // but it's probably not worth it.
                    if handler_map.is_dictionary_map() || !handler_map.is_stable() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let trap_name = (if matches!(access_mode, AccessMode::Load) {
                        self.broker().get_string()
                    } else {
                        self.broker().set_string()
                    })
                    .base
                    .base;
                    rt::local!(
                        PropertyAccessInfo,
                        trap_info = self.broker().get_property_access_info(
                            handler_map,
                            trap_name,
                            AccessMode::Load,
                            OptionalObjectRef::new()
                        )
                    );
                    if !trap_info.is_fast_data_constant() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let repr = trap_info.field_representation();
                    if !repr.is_heap_object() && !repr.is_tagged() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let trap_holder = trap_info.holder();
                    let trap_holder_ref: JSObjectRef =
                        if trap_holder.has_value() { trap_holder.value() } else { handler };
                    let trap = trap_holder_ref.get_own_fast_constant_data_property(
                        self.broker(),
                        repr,
                        trap_info.field_index(),
                        self.dependencies(),
                    );
                    if !trap.has_value() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let trap_value = trap.value_object_ref();
                    // Check that the trap is a Wasm function. We require that for spec
                    // compliance reasons: the JS-to-Wasm value conversion of parameters
                    // hides the fact that we're not emitting toString conversion operations
                    // for the property keys, which is in particular helpful when the
                    // Wasm function wants integer indices anyway.
                    if !trap_value.is_heap_object() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    // Support for other callables is not implemented.
                    if !trap_value.as_heap_object().is_js_function() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let sfi = trap_value.as_js_function().shared(self.broker());
                    let trusted_data = sfi.object().get_trusted_data(IsolateForSandbox::from_local_isolate(
                        self.broker().local_isolate_or_isolate(),
                    ));
                    let mut wasm_data = <Tagged<WasmExportedFunctionData>>::new();
                    if !try_cast_tagged_union::<WasmExportedFunctionData, _, _, _, CastTraitsWasmExportedFunctionData, _>(
                        trusted_data,
                        wasm_data.p(),
                    ) {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let wasm_signature = wasm_data.internal().sig();
                    if wasm_signature.parameter_count() < 2 {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let key_type = wasm_signature.get_param(1);
                    // Check the "target".
                    let maybe_target = proxy.get_target(self.broker());
                    if !maybe_target.has_value() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    if !Ptr::to(&mut maybe_target.arrow_object_ref()).arrow().is_js_object() {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    let target = maybe_target.value_object_ref().as_js_object();
                    if WASM_EXTERN_REF.eq_canonical_value_type(key_type) {
                        // If the prototypes would handle some keys, we cannot take the fast
                        // path, because it would let the trap handle all keys.
                        if prototypes_may_have_properties {
                            *ret.m() = OptionalElementAccessInfo::new();
                            return;
                        }
                        if !self.object_is_suitable_proxy_target(AccessInfoFactoryKeyType::String, target) {
                            *ret.m() = OptionalElementAccessInfo::new();
                            return;
                        }
                    } else if WASM_I32.eq_canonical_value_type(key_type) {
                        if !self.object_is_suitable_proxy_target(AccessInfoFactoryKeyType::Index, target) {
                            *ret.m() = OptionalElementAccessInfo::new();
                            return;
                        }
                    } else {
                        *ret.m() = OptionalElementAccessInfo::new();
                        return;
                    }
                    // Finally: all good!
                    trap_info.record_dependencies(self.dependencies());
                    if trap_holder.has_value() {
                        self.dependencies().depend_on_stable_prototype_chains(
                            trap_info.lookup_start_object_maps(),
                            WhereToStart::StartAtReceiver,
                            OptionalJSObjectRef::from_ref_js_object_ref(trap_holder.value()),
                        );
                    } else {
                        self.dependencies().depend_on_stable_map(handler_map);
                    }
                    let string_keys = WASM_EXTERN_REF.eq_canonical_value_type(key_type);
                    {
                        rt::local!(t, ElementAccessInfo);
                        ret.construct_from_value({
                            t.construct_with_map(map, trap_value, target.base.base.base, string_keys, self.zone());
                            t
                        });
                    }
                    return;
                }
                if proto_map.is_any_wasm_object_map() {
                    // Wasm objects are opaque and frozen, so we can safely skip over them.
                    prototype = proto_map.prototype(self.broker());
                    continue;
                }
                // Nothing else can occur on prototype chains.
                unreachable!();
            }
        }
        *ret.m() = OptionalElementAccessInfo::new();
    }

    pub unsafe fn compute_element_access_infos(
        &self,
        feedback: Ptr<ElementAccessFeedback>,
        access_infos: Ptr<ZoneVector<ElementAccessInfo>>,
    ) -> bool {
        let access_mode = feedback.keyed_mode().access_mode();
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            // For polymorphic loads of similar elements kinds (i.e. all tagged or all
            // double), always use the "worst case" code without a transition.  This is
            // much faster than transitioning the elements to the worst case, trading a
            // TransitionElementsKind for a CheckMaps, avoiding mutation of the array.
            rt::object!(OptionalElementAccessInfo, access_info = self.consolidate_element_load(feedback));
            if access_info
                .cast::<__optional_storage_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>>()
                .has_value()
            {
                access_infos.push_back_copy_element_access_info((*access_info).deref_mut_2());
                return true;
            }
        }
        let range = feedback.transition_groups();
        for group in rt::each(range.begin(), range.end()) {
            // DCHECK(!group.empty());
            let target = OptionalMapRef::from_ref_map_ref(*group.front());
            rt::object!(
                OptionalElementAccessInfo,
                access_info = self.compute_element_access_info(target.value(), access_mode)
            );
            if !access_info
                .cast::<__optional_storage_base<ElementAccessInfo, __optional_destruct_base<ElementAccessInfo>>>()
                .has_value()
            {
                return false;
            }
            let mut i: usize = 1;
            while i < group.size() {
                'next: {
                    let map_ref = OptionalMapRef::from_ref_map_ref(*group.index(i));
                    if !map_ref.has_value() {
                        break 'next;
                    }
                    access_info.arrow_mut().add_transition_source(map_ref.value());
                }
                i += 1;
            }
            access_infos.push_back_copy_element_access_info((*access_info).deref_mut_2());
        }
        true
    }

    pub unsafe fn compute_data_field_access_info(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        receiver_map: MapRef,
        map: MapRef,
        name: NameRef,
        holder: OptionalJSObjectRef,
        descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        rt::dcheck!(descriptor.is_found());
        // TODO(jgruber,v8:7790): Use DescriptorArrayRef instead.
        let descriptors =
            <DirectHandle<DescriptorArray>>::from_handle(map.instance_descriptors(self.broker()).object());
        let details = descriptors.get_details(descriptor);
        let details_representation = details.representation();
        if details_representation.is_none() {
            // The ICs collect feedback in PREMONOMORPHIC state already,
            // but at this point the {receiver_map} might still contain
            // fields for which the representation has not yet been
            // determined by the runtime. So we need to catch this case
            // here and fall back to use the regular IC logic instead.
            self.invalid(ret);
            return;
        }
        let field_index = FieldIndex::for_details(map.object().deref(), details);
        // Private brands are used when loading private methods, which are stored in a
        // BlockContext, an internal object.
        let mut field_type: Type =
            if name.object().is_private_brand() { Type::other_internal() } else { Type::non_internal() };
        let mut field_map = OptionalMapRef::new();
        let mut unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(self.zone());
        let descriptors_field_type = self
            .broker()
            .canonical_persistent_handle::<FieldType, _, Handle_2<FieldType>>(descriptors.get_field_type(descriptor));
        let descriptors_field_type_ref = try_make_ref_handle_object(
            self.broker(),
            Handle::from_handle(descriptors_field_type),
            Flags::<u32, u32, u32>::new(),
        );
        if !descriptors_field_type_ref.has_value() {
            self.invalid(ret);
            return;
        }
        // Note: find_field_owner may be called multiple times throughout one
        // compilation. This is safe since its result is fixed for a given map and
        // descriptor.
        let field_owner_map = map.find_field_owner(self.broker(), descriptor);
        if details_representation.is_smi() {
            field_type = Type::signed_small();
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            ));
        } else if details_representation.is_double() {
            field_type = self.type_cache.float64;
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            ));
        } else if details_representation.is_heap_object() {
            if is_none(descriptors_field_type.deref_field_type()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC) };
                match access_mode {
                    AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => {
                        self.invalid(ret);
                        return;
                    }
                    AccessMode::Load | AccessMode::Has => {}
                }
            }
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            ));
            if is_class(descriptors_field_type.deref_field_type()) {
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = try_make_ref::<_, MapRef>(
                    self.broker(),
                    FieldType::as_class(descriptors_field_type.deref_field_type()),
                    Flags::<u32, u32, u32>::new(),
                );
                if !maybe_field_map.has_value() {
                    self.invalid(ret);
                    return;
                }
                field_map = maybe_field_map;
                // field_type can only be inferred from field_map if it is stable and we
                // add a stability dependency. This happens on use in the access builder.
            }
        } else {
            check!(details_representation.is_tagged(), c"details_representation.IsTagged()");
        }
        // TODO(turbofan): We may want to do this only depending on the use
        // of the access info.
        unrecorded_dependencies.push_back(Ptr::to(&mut self.dependencies().field_type_dependency_off_the_record(
            map,
            field_owner_map,
            descriptor,
            descriptors_field_type_ref.value_object_ref(),
        )));
        let constness = map.get_property_details(self.broker, descriptor).constness();
        if matches!(constness, PropertyConstness::Const) {
            let constness_dep =
                self.dependencies().field_constness_dependency_off_the_record(map, field_owner_map, descriptor);
            if constness_dep.to_bool() {
                unrecorded_dependencies.push_back_copy(constness_dep.deref_mut());
                PropertyAccessInfo::fast_data_constant(
                    ret,
                    self.zone(),
                    receiver_map,
                    unrecorded_dependencies.p(),
                    field_index,
                    details_representation,
                    field_type,
                    field_owner_map,
                    field_map,
                    holder,
                    OptionalMapRef::new(),
                );
                return;
            }
            if !matches!(access_mode, AccessMode::Load | AccessMode::Has) {
                PropertyAccessInfo::invalid(ret, self.zone());
                return;
            }
        }
        PropertyAccessInfo::data_field(
            ret,
            self.broker(),
            self.zone(),
            receiver_map,
            unrecorded_dependencies.p(),
            field_index,
            details_representation,
            field_type,
            field_owner_map,
            field_map,
            holder,
            OptionalMapRef::new(),
        );
    }
}

pub unsafe fn accessor_access_info_helper(
    ret: Ptr<PropertyAccessInfo>,
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    broker: Ptr<JSHeapBroker>,
    ai_factory: Ptr<AccessInfoFactory>,
    receiver_map: MapRef,
    name: NameRef,
    holder_map: MapRef,
    holder: OptionalJSObjectRef,
    access_mode: AccessMode,
    get_accessors: Ptr<function_3<Handle<Object>>>,
) {
    let holder_instance_type = holder_map.instance_type();
    if holder_instance_type == instance_types::JS_MODULE_NAMESPACE_TYPE
        || holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
    {
        rt::dcheck!(holder_map.is_prototype_map());
        let proto_info = <DirectHandle<PrototypeInfo>>::from_handle(
            broker.canonical_persistent_handle::<PrototypeInfo, _, Handle_2<PrototypeInfo>>(cast::<
                PrototypeInfo,
                Union3<Smi, PrototypeInfo, PrototypeSharedClosureInfo>,
                _,
                Tagged<PrototypeInfo>,
            >(
                holder_map.object().prototype_info(),
            )),
        );
        let module_namespace = <DirectHandle<JSModuleNamespace>>::from_handle(
            broker.canonical_persistent_handle::<JSModuleNamespace, _, Handle_2<JSModuleNamespace>>(cast::<
                JSModuleNamespace,
                Union<JSModuleNamespace, Undefined>,
                _,
                Tagged<JSModuleNamespace>,
            >(
                proto_info.module_namespace(),
            )),
        );
        // A deferred module namespace triggers synchronous evaluation of its
        // module on the first non-symbol property access. We can only fold the
        // access into a direct cell load once that module is already evaluated;
        // before then, the load must go through the slow path that triggers
        // evaluation. The evaluated state is monotonic (a module never leaves
        // Evaluated), so this remains valid for the lifetime of the optimized
        // code without an extra compilation dependency.
        if holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            && !matches!(module_namespace.module().status(), ModuleStatus::Evaluated)
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell = broker.canonical_persistent_handle::<Cell, _, Handle_2<Cell>>(
            cast::<Cell, Object, _, Tagged<Cell>>(module_namespace.module().exports().lookup_with_hash(
                DirectHandle::<Object, Handle<Object>>::from_handle_name(name.object()),
                Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(name.object().deref().base.base))),
            )),
        );
        if is_any_store(access_mode) {
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-set-p-v-receiver
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
            //
            // Storing to a module namespace object is always an error or a no-op in
            // JS.
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        if is_tdz_hole_object(cell.value_with_relaxed_load_tag(RELAXED_LOAD)) {
            // This module has not been fully initialized yet.
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell_ref = try_make_ref_handle::<_, CellRef>(broker, cell, Flags::<u32, u32, u32>::new());
        if !cell_ref.has_value() {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        PropertyAccessInfo::module_export(ret, zone, receiver_map, cell_ref.value(), holder);
        return;
    }
    if matches!(access_mode, AccessMode::Has) {
        // Has is not supported for dictionary mode objects.
        rt::dcheck!(!holder_map.is_dictionary_map());
        // has_property checks don't call getter/setters, existence is sufficient.
        PropertyAccessInfo::fast_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalObjectRef::new(),
            OptionalJSObjectRef::new(),
        );
        return;
    }
    let maybe_accessors = DirectHandle::<Object, Handle<Object>>::from_handle(get_accessors.call());
    if !is_accessor_pair(maybe_accessors.deref_object()) {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let accessors = cast::<AccessorPair, Object, _, DirectHandle<AccessorPair>>(maybe_accessors);
    let accessor = broker.canonical_persistent_handle::<Object, TaggedObject, Handle<Object>>(
        if matches!(access_mode, AccessMode::Load) {
            accessors.getter_with_acquire_load_tag(ACQUIRE_LOAD)
        } else {
            accessors.setter_with_acquire_load_tag(ACQUIRE_LOAD)
        },
    );
    let accessor_ref = try_make_ref_handle_object(broker, accessor, Flags::<u32, u32, u32>::new());
    if !accessor_ref.has_value() {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let mut api_holder_ref = OptionalJSObjectRef::new();
    if !is_js_function(accessor.deref_object()) {
        rt::local!(
            CallOptimization,
            optimization = CallOptimization::construct::<LocalIsolate>(broker.local_isolate_or_isolate(), accessor)
        );
        if !optimization.is_simple_api_call()
            || optimization.is_cross_context_lazy_accessor_pair(
                broker.target_native_context().object().deref(),
                holder_map.object().deref(),
            )
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let mut holder_lookup = HolderLookup::HolderNotFound;
        let api_holder = broker.canonical_persistent_handle_handle::<_, Tagged<JSObject>>(
            optimization.lookup_holder_of_expected_type(
                broker.local_isolate_or_isolate(),
                DirectHandle::from_handle(receiver_map.object()),
                holder_lookup.p(),
            ),
        );
        if matches!(holder_lookup, HolderLookup::HolderNotFound) {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        rt::dcheck!(!matches!(holder_lookup, HolderLookup::HolderIsReceiver) || api_holder.base.is_null());
        rt::dcheck!(!matches!(holder_lookup, HolderLookup::HolderFound) || !api_holder.base.is_null());
        if !api_holder.base.is_null() {
            api_holder_ref = try_make_ref_handle::<_, JSObjectRef>(broker, api_holder, Flags::<u32, u32, u32>::new());
            if !api_holder_ref.has_value() {
                PropertyAccessInfo::invalid(ret, zone);
                return;
            }
        }
    }
    if matches!(access_mode, AccessMode::Load) {
        let cached_property_name = FunctionTemplateInfo::try_get_cached_property_name(isolate, accessor.deref_object());
        if cached_property_name.base.base.base.base.base.has_value() {
            let cached_property_name_ref =
                try_make_ref::<_, NameRef>(broker, *cached_property_name.value_mut(), Flags::<u32, u32, u32>::new());
            if cached_property_name_ref.has_value() {
                ai_factory.compute_property_access_info(
                    ret,
                    holder_map,
                    cached_property_name_ref.value(),
                    access_mode,
                    OptionalObjectRef::from_nullopt_t(NULLOPT),
                );
                if !ret.is_invalid() {
                    return;
                }
            }
        }
    }
    if holder_map.is_dictionary_map() {
        check!(!api_holder_ref.has_value(), c"!api_holder_ref.has_value()");
        PropertyAccessInfo::dictionary_proto_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            accessor_ref.value_object_ref(),
            api_holder_ref,
            name,
        );
    } else {
        PropertyAccessInfo::fast_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalObjectRef::from_ref_object_ref(accessor_ref.value_object_ref()),
            api_holder_ref,
        );
    }
}

impl AccessInfoFactory {
    pub unsafe fn compute_accessor_descriptor_access_info(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        receiver_map: MapRef,
        name: NameRef,
        holder_map: MapRef,
        holder: OptionalJSObjectRef,
        descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        rt::dcheck!(descriptor.is_found());
        let descriptors = self.broker().canonical_persistent_handle::<DescriptorArray, _, Handle_2<DescriptorArray>>(
            holder_map.object().instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD),
        );
        let get_accessors = move || {
            self.broker()
                .canonical_persistent_handle::<Object, _, Handle<Object>>(descriptors.get_strong_value(descriptor))
        };
        accessor_access_info_helper(
            ret,
            self.isolate(),
            self.zone(),
            self.broker(),
            self.p(),
            receiver_map,
            name,
            holder_map,
            holder,
            access_mode,
            Ptr::to(&mut rt::scoped::<function_3<Handle<Object>>>(rt::function!(get_accessors())).0),
        );
    }

    pub unsafe fn compute_dictionary_proto_access_info(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        receiver_map: MapRef,
        name: NameRef,
        mut holder: JSObjectRef,
        dictionary_index: InternalIndex,
        access_mode: AccessMode,
        details: PropertyDetails,
    ) {
        check!(false, c"V8_DICT_PROPERTY_CONST_TRACKING_BOOL");
        rt::dcheck!(HeapObjectRef::map(&holder, self.broker()).is_prototype_map());
        rt::dcheck!(matches!(access_mode, AccessMode::Load));
        // We can only inline accesses to constant properties.
        if !matches!(details.constness(), PropertyConstness::Const) {
            self.invalid(ret);
            return;
        }
        if matches!(details.kind(), PropertyKind::Data) {
            PropertyAccessInfo::dictionary_proto_data_constant(
                ret,
                self.zone(),
                receiver_map,
                holder,
                dictionary_index,
                name,
            );
            return;
        }
        let get_accessors = {
            let holder = holder.p();
            move || {
                JSObject::dictionary_property_at(
                    self.isolate(),
                    DirectHandle::from_handle(holder.object()),
                    dictionary_index,
                )
            }
        };
        accessor_access_info_helper(
            ret,
            self.isolate(),
            self.zone(),
            self.broker(),
            self.p(),
            receiver_map,
            name,
            holder.map(self.broker()),
            OptionalJSObjectRef::from_ref_js_object_ref(holder),
            access_mode,
            Ptr::to(&mut rt::scoped::<function_3<Handle<Object>>>(rt::function!(get_accessors())).0),
        );
    }

    pub unsafe fn try_load_property_details(
        &self,
        map: MapRef,
        maybe_holder: OptionalJSObjectRef,
        name: NameRef,
        index_out: Ptr<InternalIndex>,
        details_out: Ptr<PropertyDetails>,
    ) -> bool {
        if map.is_dictionary_map() {
            rt::dcheck!(false);
            rt::dcheck!(map.is_prototype_map());
            if !maybe_holder.has_value() {
                // TODO(v8:11457) In this situation, we have a dictionary mode prototype
                // as a receiver. Consider other means of obtaining the holder in this
                // situation.

                // Without the holder, we can't get the property details.
                return false;
            }
            let holder = <DirectHandle<JSObject>>::from_handle(Ptr::to(&mut maybe_holder.arrow()).arrow().object());
            let dict = holder.property_dictionary();
            *index_out.m() = dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(self.isolate(), <DirectHandle<Name>>::from_handle(name.object()));
            if index_out.is_found() {
                *details_out.m() = dict.details_at_name_dictionary(*index_out);
            }
        } else if is_wasm_object(map.instance_type()) {
            rt::dcheck!(index_out.is_not_found());
            // Skip to prototypes.
            return true;
        } else {
            let descriptors = map.instance_descriptors(self.broker()).object().deref();
            *index_out.m() = descriptors.search_map(name.object().deref(), map.object().deref(), true);
            if index_out.is_found() {
                *details_out.m() = descriptors.get_details(*index_out);
            }
        }
        true
    }
}

pub unsafe fn try_compute_dictionary_data_field_access_info(
    ret: Ptr<PropertyAccessInfo>,
    zone: Ptr<Zone>,
    map: MapRef,
    name: NameRef,
    handler: OptionalObjectRef,
) {
    if !handler.has_value() || !Ptr::to(&mut handler.arrow_object_ref()).arrow().is_smi() {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    // Receiver map must be a standard JSObject without access checks or
    // interceptors.
    if !map.is_dictionary_map()
        || !map.is_js_object_map()
        || map.is_js_global_object_map()
        || map.is_access_check_needed()
        || map.has_named_interceptor()
    {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let smi_handler =
        cast::<Smi, Object, _, TaggedSmi>(Ptr::to(&mut handler.arrow_object_ref()).arrow().object().deref_object());
    let smi_value = smi_handler.value();
    if !matches!(LoadHandler::get_handler_kind(smi_handler), LoadHandlerKind::Normal)
        || !<BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(smi_value as u32)
    {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let index = BitField::<u32, 7, 23, u32>::decode::<{ BitField::<u32, 7, 23, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_7 }>(
        smi_value as u32,
    );
    if index == BitField::<u32, 7, 23, u32>::MAX {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    PropertyAccessInfo::dictionary_data_field(
        ret,
        zone,
        map,
        OptionalJSObjectRef::new(),
        InternalIndex::new(index as usize),
        name,
    );
}

impl AccessInfoFactory {
    pub unsafe fn compute_property_access_info(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        mut map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalObjectRef,
    ) {
        check!(name.is_unique_name(), c"name.IsUniqueName()");
        // Dictionary property const tracking is unsupported with concurrent inlining.
        check!(!false, c"!V8_DICT_PROPERTY_CONST_TRACKING_BOOL");
        rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(self.broker()));
        if matches!(access_mode, AccessMode::Load) {
            try_compute_dictionary_data_field_access_info(ret, self.zone(), map, name, handler);
            if !ret.is_invalid() {
                return;
            }
        }
        if matches!(access_mode, AccessMode::Has) && !map.is_js_receiver_map() {
            self.invalid(ret);
            return;
        }
        // Check if it is safe to inline property access for the {map}.
        if !can_inline_property_access(map, access_mode) {
            self.invalid(ret);
            return;
        }
        // We support fast inline cases for certain JSObject getters.
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            self.lookup_special_field_accessor(ret, map, name);
            if !ret.is_invalid() {
                return;
            }
        }
        // Only relevant if V8_DICT_PROPERTY_CONST_TRACKING enabled.
        let dictionary_prototype_on_chain = false;
        let fast_mode_prototype_on_chain = false;
        // Remember the receiver map. We use {map} as loop variable.
        let receiver_map = map;
        let mut holder = OptionalJSObjectRef::new();
        // Perform the implicit ToObject for primitives here.
        // Implemented according to ES6 section 7.3.2 GetV (V, P).
        // Note: Keep sync'd with
        // CompilationDependencies::depend_on_stable_prototype_chains.
        if receiver_map.is_primitive_map() {
            let constructor =
                self.broker().target_native_context().get_constructor_function(self.broker(), receiver_map);
            if !constructor.has_value() {
                self.invalid(ret);
                return;
            }
            map = Ptr::to(&mut constructor.arrow()).arrow().initial_map(self.broker());
            rt::dcheck!(!map.is_primitive_map());
        }
        loop {
            let mut details = PropertyDetails::empty(PropertyCellType::NO_CELL);
            let mut index = InternalIndex::not_found();
            if !self.try_load_property_details(map, holder, name, index.p(), details.p()) {
                self.invalid(ret);
                return;
            }
            if index.is_found() {
                if is_any_store(access_mode) {
                    rt::dcheck!(!map.is_dictionary_map());
                    // Don't bother optimizing stores to read-only properties.
                    if details.is_read_only() {
                        self.invalid(ret);
                        return;
                    }
                    if matches!(details.kind(), PropertyKind::Data) && holder.has_value() {
                        // This is a store to a property not found on the receiver but on a
                        // prototype. According to ES6 section 9.1.9 [[Set]], we need to
                        // create a new data property on the receiver. We can still optimize
                        // if such a transition already exists.
                        self.lookup_transition(ret, receiver_map, name, holder, NONE);
                        return;
                    }
                }
                if is_defining_store(access_mode) {
                    if details.attributes() != NONE || !matches!(details.kind(), PropertyKind::Data) {
                        // We should store the property with WEC attributes, but that's not
                        // the attributes of the property that we found. We just bail out and
                        // let the runtime figure out what to do (which probably requires
                        // changing the object's map).
                        // Same for accessor case - we must reconfigure property to a data
                        // property.
                        self.invalid(ret);
                        return;
                    }
                }
                if map.is_dictionary_map() {
                    rt::dcheck!(false);
                    if fast_mode_prototype_on_chain {
                        // TODO(v8:11248) While the work on dictionary mode prototypes is in
                        // progress, we may still see fast mode objects on the chain prior to
                        // reaching a dictionary mode prototype holding the property . Due to
                        // this only being an intermediate state, we don't stupport these kind
                        // of heterogenous prototype chains.
                        self.invalid(ret);
                        return;
                    }
                    // try_load_property_details only succeeds if we know the holder.
                    self.compute_dictionary_proto_access_info(
                        ret,
                        receiver_map,
                        name,
                        holder.value(),
                        index,
                        access_mode,
                        details,
                    );
                    return;
                }
                if dictionary_prototype_on_chain {
                    // If V8_DICT_PROPERTY_CONST_TRACKING_BOOL was disabled, then a
                    // dictionary prototype would have caused a bailout earlier.
                    rt::dcheck!(false);
                    // TODO(v8:11248) We have a fast mode holder, but there was a dictionary
                    // mode prototype earlier on the chain. Note that seeing a fast mode
                    // prototype even though V8_DICT_PROPERTY_CONST_TRACKING is enabled
                    // should only be possible while the implementation of dictionary mode
                    // prototypes is work in progress. Eventually, enabling
                    // V8_DICT_PROPERTY_CONST_TRACKING will guarantee that all prototypes
                    // are always in dictionary mode, making this case unreachable. However,
                    // due to the complications of checking dictionary mode prototypes for
                    // modification, we don't attempt to support dictionary mode prototypes
                    // occuring before a fast mode holder on the chain.
                    self.invalid(ret);
                    return;
                }
                if matches!(access_mode, AccessMode::Load) && holder.has_value() {
                    self.lookup_special_field_accessor_in_holder(
                        ret,
                        receiver_map,
                        name,
                        holder.deref(),
                        details,
                        index,
                    );
                    if !ret.is_invalid() {
                        return;
                    }
                }
                if matches!(details.location(), PropertyLocation::Field) {
                    if matches!(details.kind(), PropertyKind::Data) {
                        self.compute_data_field_access_info(ret, receiver_map, map, name, holder, index, access_mode);
                        return;
                    } else {
                        rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                        // TODO(turbofan): Add support for general accessors?
                        self.invalid(ret);
                        return;
                    }
                } else {
                    rt::dcheck!(matches!(details.location(), PropertyLocation::Descriptor));
                    rt::dcheck!(matches!(details.kind(), PropertyKind::Accessor));
                    self.compute_accessor_descriptor_access_info(
                        ret,
                        receiver_map,
                        name,
                        map,
                        holder,
                        index,
                        access_mode,
                    );
                    return;
                }
            }
            // The property wasn't found on {map}. Look on the prototype if appropriate.
            rt::dcheck!(!index.is_found());
            // Don't search on the prototype chain for special indices in case of
            // integer indexed exotic objects (see ES6 section 9.4.5).
            if map.is_js_typed_array_map() && name.is_string() {
                let name_str = name.as_string();
                rt::object!(
                    access_guard = SharedStringAccessGuardIfNeeded::construct_with_str(
                        name_str.object().deref(),
                        self.broker().local_isolate_or_isolate()
                    )
                );
                if is_special_index_with_access_guard(name_str.object().deref(), access_guard) {
                    self.invalid(ret);
                    return;
                }
            }
            // Don't search on the prototype when storing in literals, or performing a
            // Define operation
            if matches!(access_mode, AccessMode::StoreInLiteral | AccessMode::Define) {
                let mut attrs = NONE;
                if name.object().is_any_private() {
                    // When PrivateNames are added to an object, they are by definition
                    // non-enumerable.
                    attrs = DONT_ENUM;
                }
                self.lookup_transition(ret, receiver_map, name, holder, attrs);
                return;
            }
            // Don't lookup private symbols on the prototype chain.
            if name.object().is_any_private() {
                self.invalid(ret);
                return;
            }
            // Walk up the prototype chain.
            // Load the map's prototype's map to guarantee that every time we use it,
            // we use the same Map.
            let prototype = map.prototype(self.broker());
            let map_prototype_map = prototype.map(self.broker());
            if !map_prototype_map.is_js_object_map() {
                // Don't allow proxies on the prototype chain.
                if !prototype.is_null() {
                    rt::dcheck!(map_prototype_map.is_js_proxy_map() || map_prototype_map.is_any_wasm_object_map());
                    self.invalid(ret);
                    return;
                }
                rt::dcheck!(ObjectRef::is_null(&prototype));
                if dictionary_prototype_on_chain {
                    // TODO(v8:11248) See earlier comment about
                    // dictionary_prototype_on_chain. We don't support absent properties
                    // with dictionary mode prototypes on the chain, either. This is again
                    // just due to how we currently deal with dependencies for dictionary
                    // properties during finalization.
                    self.invalid(ret);
                    return;
                }
                // Store to property not found on the receiver or any prototype, we need
                // to transition to a new data property.
                // Implemented according to ES6 section 9.1.9 [[Set]] (P, V, Receiver)
                if matches!(access_mode, AccessMode::Store) {
                    self.lookup_transition(ret, receiver_map, name, holder, NONE);
                    return;
                }
                // The property was not found (access returns undefined or throws
                // depending on the language mode of the load operation.
                // Implemented according to ES6 section 9.1.8 [[Get]] (P, Receiver)
                PropertyAccessInfo::not_found(ret, self.zone(), receiver_map, holder);
                return;
            }
            check!(prototype.is_js_object(), c"prototype.IsJSObject()");
            holder = OptionalJSObjectRef::from_ref_js_object_ref(prototype.as_js_object());
            map = map_prototype_map;
            if !can_inline_property_access(map, access_mode) {
                self.invalid(ret);
                return;
            }
            // Successful lookup on prototype chain needs to guarantee that all the
            // prototypes up to the holder have stable maps, except for dictionary-mode
            // prototypes. We currently do this by taking a
            // depend_on_stable_prototype_chains dependency in the caller.
            //
            // TODO(jgruber): This is brittle and easy to miss. Consider a refactor
            // that moves the responsibility of taking the dependency into
            // AccessInfoFactory.
        }
    }

    /// Merge the given {infos} to a single one and record any dependencies. If the
    /// merge is not possible, the result has kind {kInvalid} and no dependencies
    /// are recorded.
    pub unsafe fn finalize_property_access_infos_as_one(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        access_infos: Ptr<ZoneVector<PropertyAccessInfo>>,
        access_mode: AccessMode,
    ) {
        let mut merged_access_infos = ZoneVector::<PropertyAccessInfo>::new(self.zone());
        {
            rt::local!(t, ZoneVector<PropertyAccessInfo>);
            self.merge_property_access_infos(
                {
                    t.construct_copy(access_infos);
                    t
                },
                access_mode,
                merged_access_infos.p(),
            );
        }
        if merged_access_infos.size() == 1 {
            let result = merged_access_infos.front_mut();
            if !result.is_invalid() {
                result.record_dependencies(self.dependencies());
                ret.construct_copy(result);
                return;
            }
        }
        self.invalid(ret);
    }
}

impl PropertyAccessInfo {
    pub unsafe fn record_dependencies(&self, dependencies: Ptr<CompilationDependencies>) {
        for d in rt::values(self.unrecorded_dependencies.begin_mut(), self.unrecorded_dependencies.end_mut()) {
            dependencies.record_dependency(d);
        }
        self.unrecorded_dependencies.clear();
    }
}

impl AccessInfoFactory {
    /// Merge as many of the given {infos} as possible and record any dependencies.
    /// Return false iff any of them was invalid, in which case no dependencies are
    /// recorded.
    /// TODO(neis): Make access_mode part of access info?
    pub unsafe fn finalize_property_access_infos(
        &self,
        access_infos: Ptr<ZoneVector<PropertyAccessInfo>>,
        access_mode: AccessMode,
        result: Ptr<ZoneVector<PropertyAccessInfo>>,
    ) -> bool {
        if access_infos.empty() {
            return false;
        }
        {
            rt::local!(t, ZoneVector<PropertyAccessInfo>);
            self.merge_property_access_infos(
                {
                    t.construct_copy(access_infos);
                    t
                },
                access_mode,
                result,
            );
        }
        for info in rt::each(result.begin_mut(), result.end_mut()) {
            if info.is_invalid() {
                return false;
            }
        }
        for info in rt::each(result.begin_mut(), result.end_mut()) {
            info.record_dependencies(self.dependencies());
        }
        true
    }

    pub unsafe fn merge_property_access_infos(
        &self,
        infos: Ptr<ZoneVector<PropertyAccessInfo>>,
        access_mode: AccessMode,
        result: Ptr<ZoneVector<PropertyAccessInfo>>,
    ) {
        // DCHECK(result->empty());
        let mut it = infos.begin_mut();
        let end = infos.end_mut();
        while it != end {
            let mut merged = false;
            let mut ot = it.add(1);
            while ot != end {
                if ot.merge(it, access_mode, self.zone()) {
                    merged = true;
                    break;
                }
                ot = ot.add(1);
            }
            if !merged {
                result.push_back_copy_property_access_info(it);
            }
            it = it.add(1);
        }
        check!(!result.empty(), c"!result->empty()");
    }

    pub unsafe fn dependencies(&self) -> Ptr<CompilationDependencies> { self.broker().dependencies() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.broker().isolate() }
}

pub unsafe fn generalize_elements_kind(
    mut this_kind: ElementsKind,
    mut that_kind: ElementsKind,
) -> Maybe<ElementsKind> {
    if is_holey_elements_kind(this_kind) {
        that_kind = get_holey_elements_kind(that_kind);
    } else if is_holey_elements_kind(that_kind) {
        this_kind = get_holey_elements_kind(this_kind);
    }
    if this_kind == that_kind {
        return just_copy(this_kind);
    }
    if is_double_elements_kind(that_kind) == is_double_elements_kind(this_kind) {
        if is_more_general_elements_kind_transition(that_kind, this_kind) {
            return just_copy(this_kind);
        }
        if is_more_general_elements_kind_transition(this_kind, that_kind) {
            return just_copy(that_kind);
        }
    }
    nothing::<ElementsKind>()
}

impl AccessInfoFactory {
    pub unsafe fn consolidate_element_load(
        &self,
        ret: Ptr<OptionalElementAccessInfo>,
        feedback: Ptr<ElementAccessFeedback>,
    ) {
        if feedback.transition_groups().empty() {
            *ret.m() = OptionalElementAccessInfo::new();
            return;
        }
        // DCHECK(!feedback.transition_groups().front().empty());
        let first_map = *feedback.transition_groups().front().front();
        let instance_type = first_map.instance_type();
        let mut elements_kind = first_map.elements_kind();
        let mut maps = ZoneVector::<MapRef>::new(self.zone());
        let range = feedback.transition_groups();
        for group in rt::each(range.begin(), range.end()) {
            for map in rt::values(group.begin(), group.end()) {
                if map.instance_type() != instance_type || !map.can_inline_element_access() {
                    *ret.m() = OptionalElementAccessInfo::new();
                    return;
                }
                if !generalize_elements_kind(elements_kind, map.elements_kind()).to(elements_kind.p()) {
                    *ret.m() = OptionalElementAccessInfo::new();
                    return;
                }
                maps.push_back_copy(map.p());
            }
        }
        rt::local!(t, ElementAccessInfo);
        ret.construct_from_value({
            t.construct(maps.p(), elements_kind, self.zone());
            t
        });
    }

    pub unsafe fn lookup_special_field_accessor(&self, ret: Ptr<PropertyAccessInfo>, map: MapRef, name: NameRef) {
        // Check for String::length field accessor.
        if map.is_string_map() {
            if Name::equals_isolate(
                self.isolate(),
                DirectHandle::from_handle(name.object()),
                DirectHandle::from_handle_internalized_string(self.isolate().factory().length_string()),
            ) {
                PropertyAccessInfo::string_length(ret, self.zone(), map);
                return;
            }
            self.invalid(ret);
            return;
        }
        if map.is_js_primitive_wrapper_map()
            && (matches!(map.elements_kind(), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
                || matches!(map.elements_kind(), ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS))
        {
            if Name::equals_isolate(
                self.isolate(),
                DirectHandle::from_handle(name.object()),
                DirectHandle::from_handle_internalized_string(self.isolate().factory().length_string()),
            ) {
                PropertyAccessInfo::string_wrapper_length(ret, self.zone(), map);
                return;
            }
        }
        // Check for special JSObject field accessors. Mirrors
        // Accessors::is_js_object_field_accessor, inlined here to use the snapshotted
        // MapRef instance type rather than reading the live Map.
        if map.is_js_array_map()
            && !map.is_dictionary_map()
            && Name::equals_isolate(
                self.isolate(),
                DirectHandle::from_handle(name.object()),
                DirectHandle::from_handle_internalized_string(self.isolate().factory().length_string()),
            )
        {
            let field_index =
                FieldIndex::for_in_object_offset(offset_of!(JSArray, length) as i32, FieldIndexEncoding::Tagged);
            let mut field_representation = Representation::tagged();
            // The JSArray::length property is a smi in the range
            // [0, FixedDoubleArray::kMaxLength] in case of fast double
            // elements, a smi in the range [0, FixedArray::MAX_LENGTH]
            // in case of other fast elements, and [0, kMaxUInt32] in
            // case of other arrays.
            let field_type: Type;
            if is_double_elements_kind(map.elements_kind()) {
                field_type = self.type_cache.fixed_double_array_length_type;
                field_representation = Representation::smi();
            } else if is_fast_elements_kind(map.elements_kind()) {
                field_type = self.type_cache.fixed_array_length_type;
                field_representation = Representation::smi();
            } else {
                field_type = self.type_cache.js_array_length_type;
            }
            // Special fields are always mutable.
            PropertyAccessInfo::data_field(
                ret,
                self.broker(),
                self.zone(),
                map,
                Ptr::to(&mut ZoneVector::with_list(initializer_list::<Ptr<CompilationDependency>>::new(), self.zone())),
                field_index,
                field_representation,
                field_type,
                map,
                OptionalMapRef::new(),
                OptionalJSObjectRef::new(),
                OptionalMapRef::new(),
            );
            return;
        }
        self.invalid(ret);
    }

    pub unsafe fn lookup_special_field_accessor_in_holder(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        receiver_map: MapRef,
        name: NameRef,
        holder: JSObjectRef,
        details: PropertyDetails,
        index: InternalIndex,
    ) {
        // Check whether we're accessing the `length` property in a TypedArray
        // prototype.
        if V8_FLAGS.typed_array_length_loading.to_value()
            && receiver_map.is_js_typed_array_map()
            && !receiver_map.is_js_detached_typed_array_map()
            && !is_rab_gsab_typed_array_elements_kind(receiver_map.elements_kind())
            && Name::equals_isolate(
                self.isolate(),
                DirectHandle::from_handle(name.object()),
                DirectHandle::from_handle_internalized_string(self.isolate().factory().length_string()),
            )
            && matches!(details.location(), PropertyLocation::Descriptor)
        {
            let descriptors = holder.map(self.broker).object().instance_descriptors_with_acquire_load_tag(ACQUIRE_LOAD);
            let maybe_accessors = descriptors.get_strong_value(index);
            if is_accessor_pair(maybe_accessors) {
                let accessors = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(maybe_accessors);
                let maybe_getter = accessors.getter_with_acquire_load_tag(ACQUIRE_LOAD);
                let mut getter = <Tagged<JSFunction>>::new();
                if try_cast::<
                    JSFunction,
                    Object,
                    _,
                    _,
                    CastTraitsImpl<JSFunction>,
                    CastTraitsJSFunction,
                    (),
                    _,
                    CastTraitsJSFunction,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(maybe_getter, getter.p())
                {
                    if getter.shared().has_builtin_id()
                        && getter.shared().builtin_id() == builtin::TypedArrayPrototypeLength
                    {
                        if V8_FLAGS.turbolev.to_value()
                            || self.broker.dependencies().depend_on_array_buffer_detaching_protector()
                        {
                            // Maglev and Turbolev will add the ArrayBufferDetachingProtector
                            // dependency themselves and handle the case where they cannot do
                            // so. Turbofan doesn't.
                            self.dependencies().depend_on_stable_prototype_chain(
                                receiver_map,
                                WhereToStart::StartAtPrototype,
                                OptionalJSObjectRef::from_ref_js_object_ref(holder),
                            );
                            PropertyAccessInfo::typed_array_length(ret, self.zone(), receiver_map);
                            return;
                        }
                    }
                }
            }
        }
        self.invalid(ret);
    }

    pub unsafe fn lookup_transition(
        &self,
        ret: Ptr<PropertyAccessInfo>,
        map: MapRef,
        name: NameRef,
        holder: OptionalJSObjectRef,
        attrs: PropertyAttributes,
    ) {
        // Check if the {map} has a data transition with the given {name}.
        let transition = Ptr::to(&mut TransitionsAccessor::new(self.isolate(), map.object().deref(), true))
            .search_transition(name.object().deref(), PropertyKind::Data, attrs);
        if transition.base.is_null() {
            self.invalid(ret);
            return;
        }
        let maybe_transition_map = try_make_ref::<_, MapRef>(self.broker(), transition, Flags::<u32, u32, u32>::new());
        if !maybe_transition_map.has_value() {
            self.invalid(ret);
            return;
        }
        let transition_map = maybe_transition_map.value();
        let number = transition_map.object().last_added();
        let descriptors =
            <DirectHandle<DescriptorArray>>::from_handle(transition_map.instance_descriptors(self.broker()).object());
        let details = descriptors.get_details(number);
        // Don't bother optimizing stores to read-only properties.
        if details.is_read_only() {
            self.invalid(ret);
            return;
        }
        // TODO(bmeurer): Handle transition to data constant?
        if !matches!(details.location(), PropertyLocation::Field) {
            self.invalid(ret);
            return;
        }
        let details_representation = details.representation();
        if details_representation.is_none() {
            self.invalid(ret);
            return;
        }
        let field_index = FieldIndex::for_details(transition_map.object().deref(), details);
        let mut field_type = Type::non_internal();
        let mut field_map = OptionalMapRef::new();
        rt::dcheck!(eq_object_ref(
            transition_map.base.base,
            transition_map.find_field_owner(self.broker(), number).base.base
        ));
        let mut unrecorded_dependencies = ZoneVector::<Ptr<CompilationDependency>>::new(self.zone());
        if details_representation.is_smi() {
            field_type = Type::signed_small();
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            ));
        } else if details_representation.is_double() {
            field_type = self.type_cache.float64;
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            ));
        } else if details_representation.is_heap_object() {
            // Extract the field type from the property details (make sure its
            // representation is tagged_pointer to reflect the heap object case).
            // TODO(jgruber,v8:7790): Use DescriptorArrayRef instead.
            let descriptors_field_type = self
                .broker()
                .canonical_persistent_handle::<FieldType, _, Handle_2<FieldType>>(descriptors.get_field_type(number));
            let descriptors_field_type_ref = try_make_ref_handle_object(
                self.broker(),
                Handle::from_handle(descriptors_field_type),
                Flags::<u32, u32, u32>::new(),
            );
            if !descriptors_field_type_ref.has_value() {
                self.invalid(ret);
                return;
            }
            if is_none(descriptors_field_type.deref_field_type()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC) };
                self.invalid(ret);
                return;
            }
            unrecorded_dependencies.push_back(Ptr::to(
                &mut self.dependencies().field_representation_dependency_off_the_record(
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            ));
            if is_class(descriptors_field_type.deref_field_type()) {
                unrecorded_dependencies.push_back(Ptr::to(
                    &mut self.dependencies().field_type_dependency_off_the_record(
                        transition_map,
                        transition_map,
                        number,
                        descriptors_field_type_ref.deref_object_ref(),
                    ),
                ));
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = try_make_ref::<_, MapRef>(
                    self.broker(),
                    FieldType::as_class(descriptors_field_type.deref_field_type()),
                    Flags::<u32, u32, u32>::new(),
                );
                if !maybe_field_map.has_value() {
                    self.invalid(ret);
                    return;
                }
                field_map = maybe_field_map;
                // field_type can only be inferred from field_map if it is stable and we
                // add a stability dependency. This happens on use in the access builder.
            }
        }
        unrecorded_dependencies
            .push_back(Ptr::to(&mut self.dependencies().transition_dependency_off_the_record(transition_map)));
        // Transitioning stores *may* store to const fields. The resulting
        // data_constant access infos can be distinguished from later, i.e. redundant,
        // stores to the same constant field by the presence of a transition map.

        let constness = transition_map.get_property_details(self.broker, number).constness();
        match constness {
            PropertyConstness::Const => {
                let constness_dep = self.dependencies().field_constness_dependency_off_the_record(
                    transition_map,
                    transition_map,
                    number,
                );
                if constness_dep.to_bool() {
                    unrecorded_dependencies.push_back_copy(constness_dep.deref_mut());
                    PropertyAccessInfo::fast_data_constant(
                        ret,
                        self.zone(),
                        map,
                        unrecorded_dependencies.p(),
                        field_index,
                        details_representation,
                        field_type,
                        transition_map,
                        field_map,
                        holder,
                        OptionalMapRef::from_ref_map_ref(transition_map),
                    );
                    return;
                }
                PropertyAccessInfo::invalid(ret, self.zone());
            }
            PropertyConstness::Mutable => {
                PropertyAccessInfo::data_field(
                    ret,
                    self.broker(),
                    self.zone(),
                    map,
                    unrecorded_dependencies.p(),
                    field_index,
                    details_representation,
                    field_type,
                    transition_map,
                    field_map,
                    holder,
                    OptionalMapRef::from_ref_map_ref(transition_map),
                );
            }
        }
    }
}
