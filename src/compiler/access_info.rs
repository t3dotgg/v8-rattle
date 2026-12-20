// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-info.cc, src/compiler/access-info.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::include::v8_maybe::{Maybe, just, nothing_elements_kind};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseElementAccessInfo, OptionalStorageBaseElementAccessInfo, optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_7, BitFieldBool6U32, BitFieldU32_7_23};
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::logging::{check, cmp_eq_impl_13, unreachable, v8_fatal};
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{ACQUIRE_LOAD, RELAXED_LOAD, WhereToStart};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, CompilationDependency};
use crate::src::compiler::heap_refs::{
    AccessMode, ArrowOperatorHelper, CellRef, DescriptorArrayRef, HeapObjectRef, JSFunctionRef, JSObjectRef,
    JSProxyRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef, SharedFunctionInfoRef, StringRef,
    eq_object_ref, is_any_store, is_defining_store, ne,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, MapUpdaterGuardIfNeeded, try_make_ref, try_make_ref_handle, try_make_ref_handle_object,
};
use crate::src::compiler::processed_feedback::{ElementAccessFeedback, KeyedAccessMode};
use crate::src::compiler::simplified_operator::ConstFieldInfo;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::call_optimization::{CallOptimization, HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, LoadHandlerKind};
use crate::src::numbers::conversions::is_special_index_with_access_guard;
use crate::src::objects::casting::{cast, try_cast, try_cast_tagged_union};
use crate::src::objects::cell::Cell;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{BaseNameDictionaryShape, Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, get_holey_elements_kind, is_double_elements_kind, is_fast_elements_kind, is_holey_elements_kind,
    is_more_general_elements_kind_transition, is_rab_gsab_typed_array_elements_kind,
};
use crate::src::objects::field_index::{FieldIndex, FieldIndexEncoding};
use crate::src::objects::field_type::{FieldType, is_class, is_none};
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{is_accessor_pair, is_js_function};
use crate::src::objects::instance_type::is_wasm_object;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::{Map, is_boolean_map};
use crate::src::objects::module::{JSModuleNamespace, Module, ModuleStatus};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{
    CastTraitsWasmExportedFunctionData, Object, is_custom_elements_receiver_instance_type,
    is_special_receiver_instance_type,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_tdz_hole_object;
use crate::src::objects::property_details::{
    DONT_ENUM, NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind,
    PropertyLocation, Representation,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::SharedStringAccessGuardIfNeeded;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedJSModuleNamespace, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::trusted_object::TrustedObject;
use crate::src::objects::union::{Union, UnionPrototypeInfoSmi};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{CanonicalValueType, WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

/// This class encapsulates all information required to access a certain element.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessInfo {
    pub elements_kind: ElementsKind,
    pub string_keys: bool,
    pub lookup_start_object_maps: ZoneVector<MapRef>,
    pub transition_sources: ZoneVector<MapRef>,
    pub accessor: OptionalRef<ObjectRef>,
    pub target: OptionalRef<ObjectRef>,
}

impl ElementAccessInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).elements_kind = (*p1).elements_kind;
        (*this).string_keys = (*p1).string_keys;
        ZoneVector::<MapRef>::construct_copy(
            &raw mut (*this).lookup_start_object_maps,
            &raw const (*p1).lookup_start_object_maps,
        );
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).transition_sources, &raw const (*p1).transition_sources);
        (*this).accessor = (*p1).accessor;
        (*this).target = (*p1).target;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).elements_kind = (*p1).elements_kind;
        (*this).string_keys = (*p1).string_keys;
        ZoneVector::<MapRef>::construct_move(
            &raw mut (*this).lookup_start_object_maps,
            &raw mut (*p1).lookup_start_object_maps,
        );
        ZoneVector::<MapRef>::construct_move(&raw mut (*this).transition_sources, &raw mut (*p1).transition_sources);
        (*this).accessor = (*p1).accessor;
        (*this).target = (*p1).target;
    }
}

impl ConstructCopy<*const ElementAccessInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for ElementAccessInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ElementAccessInfo::construct_copy(this, p1) }
}

impl ConstructCopy<*mut ElementAccessInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for ElementAccessInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ElementAccessInfo::construct_move(this, p1) }
}

impl ElementAccessInfo {
    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind }

    #[inline]
    pub unsafe fn lookup_start_object_maps(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).lookup_start_object_maps
    }

    #[inline]
    pub unsafe fn transition_sources(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).transition_sources
    }

    #[inline]
    pub unsafe fn add_transition_source(this: *mut Self, map: MapRef) {
        let _cmp =
            cmp_eq_impl_13::<usize, i32>(ZoneVector::<MapRef>::size(&raw const (*this).lookup_start_object_maps), 1);
        rt::check!(_cmp, v8_fatal, c"lookup_start_object_maps_.size() == 1");
        check!(!Self::is_proxy_on_prototype(this), c"!is_proxy_on_prototype()");
        ZoneVector::<MapRef>::push_back(&raw mut (*this).transition_sources, &raw const map);
    }

    /// Indicates whether this {ElementAccessInfo} is for the standard case
    /// where elements are directly on the receiver, or the special case where
    /// Proxy traps found on the prototype chain are handling the access.
    #[inline]
    pub unsafe fn is_proxy_on_prototype(this: *const Self) -> bool {
        // Either both of {accessor} and {target} must be present, or neither.
        (*this).accessor.has_value()
    }

    /// Only for Proxy-on-Prototype mode: records whether the Proxy trap expects
    /// string keys or integer keys.
    #[inline]
    pub unsafe fn string_keys(this: *const Self) -> bool { (*this).string_keys }

    #[inline]
    pub unsafe fn accessor(this: *const Self) -> OptionalRef<ObjectRef> { (*this).accessor }

    #[inline]
    pub unsafe fn target(this: *const Self) -> OptionalRef<ObjectRef> { (*this).target }
}

/// This class encapsulates all information required to access a certain
/// object property, either on the object itself or on the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessInfo {
    /// Members used for fast and dictionary mode holders:
    pub kind: PropertyAccessInfoKind,
    pub lookup_start_object_maps: ZoneVector<MapRef>,
    pub constant: OptionalRef<ObjectRef>,
    pub holder: OptionalRef<JSObjectRef>,
    pub api_holder: OptionalRef<JSObjectRef>,
    /// Members only used for fast mode holders:
    pub unrecorded_dependencies: ZoneVector<*const CompilationDependency>,
    pub transition_map: OptionalRef<MapRef>,
    pub field_index: FieldIndex,
    pub field_representation: Representation,
    pub field_type: Type,
    pub field_owner_map: OptionalRef<MapRef>,
    pub field_map: OptionalRef<MapRef>,
    /// Members only used for dictionary mode holders:
    pub dictionary_index: InternalIndex,
    pub name: OptionalRef<NameRef>,
    /// Members only used for TypedArrayLength:
    pub elements_kind: ElementsKind,
}

impl PropertyAccessInfo {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).kind = (*p1).kind;
        ZoneVector::<MapRef>::construct_copy(
            &raw mut (*this).lookup_start_object_maps,
            &raw const (*p1).lookup_start_object_maps,
        );
        (*this).constant = (*p1).constant;
        (*this).holder = (*p1).holder;
        (*this).api_holder = (*p1).api_holder;
        ZoneVector::<*const CompilationDependency>::construct_copy(
            &raw mut (*this).unrecorded_dependencies,
            &raw const (*p1).unrecorded_dependencies,
        );
        (*this).transition_map = (*p1).transition_map;
        (*this).field_index = (*p1).field_index;
        (*this).field_representation = (*p1).field_representation;
        (*this).field_type = (*p1).field_type;
        (*this).field_owner_map = (*p1).field_owner_map;
        (*this).field_map = (*p1).field_map;
        (*this).dictionary_index = (*p1).dictionary_index;
        (*this).name = (*p1).name;
        (*this).elements_kind = (*p1).elements_kind;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).kind = (*p1).kind;
        ZoneVector::<MapRef>::construct_move(
            &raw mut (*this).lookup_start_object_maps,
            &raw mut (*p1).lookup_start_object_maps,
        );
        (*this).constant = (*p1).constant;
        (*this).holder = (*p1).holder;
        (*this).api_holder = (*p1).api_holder;
        ZoneVector::<*const CompilationDependency>::construct_move(
            &raw mut (*this).unrecorded_dependencies,
            &raw mut (*p1).unrecorded_dependencies,
        );
        (*this).transition_map = (*p1).transition_map;
        (*this).field_index = (*p1).field_index;
        (*this).field_representation = (*p1).field_representation;
        (*this).field_type = (*p1).field_type;
        (*this).field_owner_map = (*p1).field_owner_map;
        (*this).field_map = (*p1).field_map;
        (*this).dictionary_index = (*p1).dictionary_index;
        (*this).name = (*p1).name;
        (*this).elements_kind = (*p1).elements_kind;
    }
}

pub trait Assign: Sized {
    unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self;
}

impl PropertyAccessInfo {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).kind = (*p1).kind;
        ZoneVector::<MapRef>::assign_zone_vector(
            &raw mut (*this).lookup_start_object_maps,
            &raw const (*p1).lookup_start_object_maps,
        );
        (*this).constant = (*p1).constant;
        (*this).holder = (*p1).holder;
        (*this).api_holder = (*p1).api_holder;
        ZoneVector::<*const CompilationDependency>::assign_zone_vector(
            &raw mut (*this).unrecorded_dependencies,
            &raw const (*p1).unrecorded_dependencies,
        );
        (*this).transition_map = (*p1).transition_map;
        (*this).field_index = (*p1).field_index;
        (*this).field_representation = (*p1).field_representation;
        (*this).field_type = (*p1).field_type;
        (*this).field_owner_map = (*p1).field_owner_map;
        (*this).field_map = (*p1).field_map;
        (*this).dictionary_index = (*p1).dictionary_index;
        (*this).name = (*p1).name;
        (*this).elements_kind = (*p1).elements_kind;
        this
    }
}

impl ConstructCopy<*const PropertyAccessInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for PropertyAccessInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PropertyAccessInfo::construct_copy(this, p1) }
}

impl ConstructCopy<*mut PropertyAccessInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for PropertyAccessInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PropertyAccessInfo::construct_move(this, p1) }
}

impl Assign for PropertyAccessInfo {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self { PropertyAccessInfo::assign(this, p1) }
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
    pub unsafe fn is_invalid(this: *const Self) -> bool { matches!(Self::kind(this), PropertyAccessInfoKind::Invalid) }

    #[inline]
    pub unsafe fn is_not_found(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::NotFound)
    }

    #[inline]
    pub unsafe fn is_fast_data_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::FastDataConstant)
    }

    #[inline]
    pub unsafe fn is_fast_accessor_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::FastAccessorConstant)
    }

    #[inline]
    pub unsafe fn is_module_export(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::ModuleExport)
    }

    #[inline]
    pub unsafe fn is_string_length(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::StringLength)
    }

    #[inline]
    pub unsafe fn is_string_wrapper_length(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::StringWrapperLength)
    }

    #[inline]
    pub unsafe fn is_typed_array_length(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::TypedArrayLength)
    }

    #[inline]
    pub unsafe fn is_dictionary_data_field(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::DictionaryDataField)
    }

    #[inline]
    pub unsafe fn is_dictionary_proto_data_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::DictionaryProtoDataConstant)
    }

    #[inline]
    pub unsafe fn is_dictionary_proto_accessor_constant(this: *const Self) -> bool {
        matches!(Self::kind(this), PropertyAccessInfoKind::DictionaryProtoAccessorConstant)
    }

    #[inline]
    pub unsafe fn has_transition_map(this: *const Self) -> bool { Self::transition_map(this).has_value() }

    #[inline]
    pub unsafe fn has_dictionary_holder(this: *const Self) -> bool {
        matches!(
            (*this).kind,
            PropertyAccessInfoKind::DictionaryDataField
                | PropertyAccessInfoKind::DictionaryProtoDataConstant
                | PropertyAccessInfoKind::DictionaryProtoAccessorConstant
        )
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> PropertyAccessInfoKind { (*this).kind }

    /// The object where the property definition was found.
    #[inline]
    pub unsafe fn holder(this: *const Self) -> OptionalRef<JSObjectRef> {
        // TODO(neis): There was a CHECK here that tries to protect against
        // using the access info without recording its dependencies first.
        // Find a more suitable place for it.
        (*this).holder
    }

    #[inline]
    pub unsafe fn transition_map(this: *const Self) -> OptionalRef<MapRef> { (*this).transition_map }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> OptionalRef<ObjectRef> { (*this).constant }

    #[inline]
    pub unsafe fn field_index(this: *const Self) -> FieldIndex { (*this).field_index }

    #[inline]
    pub unsafe fn field_type(this: *const Self) -> Type { (*this).field_type }

    #[inline]
    pub unsafe fn field_representation(this: *const Self) -> Representation { (*this).field_representation }

    #[inline]
    pub unsafe fn field_map(this: *const Self) -> OptionalRef<MapRef> { (*this).field_map }

    #[inline]
    pub unsafe fn lookup_start_object_maps(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).lookup_start_object_maps
    }

    #[inline]
    pub unsafe fn dictionary_index(this: *const Self) -> InternalIndex { (*this).dictionary_index }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name.value() }

    #[inline]
    pub unsafe fn set_elements_kind(this: *mut Self, elements_kind: ElementsKind) {
        (*this).elements_kind = elements_kind;
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind }
}

/// Factory class for {ElementAccessInfo}s and {PropertyAccessInfo}s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessInfoFactory {
    pub broker: *mut JSHeapBroker,
    pub type_cache: *const TypeCache,
    pub zone: *mut Zone,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessInfoFactoryKeyType {
    String,
    Index,
}

impl AccessInfoFactory {
    #[inline]
    pub unsafe fn invalid(ret: *mut PropertyAccessInfo, this: *const Self) {
        PropertyAccessInfo::invalid(ret, Self::zone(this));
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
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
    if is_boolean_map(MapRef::object(&raw const map).deref()) {
        return true;
    }
    if MapRef::instance_type(&raw const map) < instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE {
        return true;
    }
    if MapRef::is_js_object_map(&raw const map) {
        if MapRef::is_dictionary_map(&raw const map) {
            if !false {
                return false;
            }
            return matches!(access_mode, AccessMode::Load) && MapRef::is_prototype_map(&raw const map);
        }
        // TODO(verwaest): Allowlist contexts to which we have access.
        return !MapRef::has_named_interceptor(&raw const map) && !MapRef::is_access_check_needed(&raw const map);
    }
    if MapRef::is_any_wasm_object_map(&raw const map) {
        // Accesses to Wasm objects all go through the prototype chain, but
        // we can't express that in this helper function.
        return true;
    }
    false
}

pub unsafe fn print_access_mode(os: *mut basic_ostream, access_mode: AccessMode) -> *mut basic_ostream {
    match access_mode {
        AccessMode::Load => print_str(os, c"Load".as_ptr()),
        AccessMode::Store => print_str(os, c"Store".as_ptr()),
        AccessMode::StoreInLiteral => print_str(os, c"StoreInLiteral".as_ptr()),
        AccessMode::Has => print_str(os, c"Has".as_ptr()),
        AccessMode::Define => print_str(os, c"Define".as_ptr()),
    }
}

impl PrintOpcode<AccessMode> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, access_mode: AccessMode) -> Self { print_access_mode(os, access_mode) }
}

impl ElementAccessInfo {
    pub unsafe fn construct(
        this: *mut Self,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
        elements_kind: ElementsKind,
        zone: *mut Zone,
    ) {
        (*this).elements_kind = elements_kind;
        (*this).string_keys = false;
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).lookup_start_object_maps, lookup_start_object_maps);
        (*this).transition_sources = ZoneVector::<MapRef>::new(zone);
        (*this).accessor = OptionalRef::<ObjectRef>::new();
        (*this).target = OptionalRef::<ObjectRef>::new();
        check!(!ZoneVector::<MapRef>::empty(lookup_start_object_maps), c"!lookup_start_object_maps.empty()");
    }

    /// For Proxy-on-Prototype mode.
    pub unsafe fn construct_with_map(
        this: *mut Self,
        map: MapRef,
        accessor: ObjectRef,
        target: ObjectRef,
        string_keys: bool,
        zone: *mut Zone,
    ) {
        (*this).elements_kind = ElementsKind::NO_ELEMENTS;
        (*this).string_keys = string_keys;
        (*this).lookup_start_object_maps = ZoneVector::<MapRef>::with_list(
            initializer_list::<MapRef> { __begin: &[map] as *const [MapRef; 1] as *const MapRef, __size: 1 },
            zone,
        );
        (*this).transition_sources = ZoneVector::<MapRef>::new(zone);
        (*this).accessor = OptionalRef::<ObjectRef>::from_ref_object_ref(accessor);
        (*this).target = OptionalRef::<ObjectRef>::from_ref_object_ref(target);
    }
}

impl PropertyAccessInfo {
    pub unsafe fn invalid(ret: *mut Self, zone: *mut Zone) { Self::construct(ret, zone); }

    pub unsafe fn not_found(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef, holder: OptionalRef<JSObjectRef>) {
        Self::construct_with_kind(
            ret,
            zone,
            PropertyAccessInfoKind::NotFound,
            holder,
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn data_field(
        ret: *mut Self,
        broker: *mut JSHeapBroker,
        zone: *mut Zone,
        receiver_map: MapRef,
        dependencies: *mut ZoneVector<*const CompilationDependency>,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalRef<MapRef>,
        holder: OptionalRef<JSObjectRef>,
        transition_map: OptionalRef<MapRef>,
    ) {
        Self::construct_with_kind_and_kind(
            ret,
            PropertyAccessInfoKind::DataField,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
            dependencies,
        );
    }

    pub unsafe fn fast_data_constant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        dependencies: *mut ZoneVector<*const CompilationDependency>,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalRef<MapRef>,
        holder: OptionalRef<JSObjectRef>,
        transition_map: OptionalRef<MapRef>,
    ) {
        Self::construct_with_kind_and_kind(
            ret,
            PropertyAccessInfoKind::FastDataConstant,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
            dependencies,
        );
    }

    pub unsafe fn fast_accessor_constant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        constant: OptionalRef<ObjectRef>,
        api_holder: OptionalRef<JSObjectRef>,
    ) {
        // name
        Self::construct_with_kind_and_constant(
            ret,
            zone,
            PropertyAccessInfoKind::FastAccessorConstant,
            holder,
            constant,
            api_holder,
            OptionalRef::<NameRef>::new(),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn module_export(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        cell: CellRef,
        holder: OptionalRef<JSObjectRef>,
    ) {
        // constant
        // api_holder
        // name
        Self::construct_with_kind_and_constant(
            ret,
            zone,
            PropertyAccessInfoKind::ModuleExport,
            holder,
            OptionalRef::<ObjectRef>::from_ref_cell_ref(cell),
            OptionalRef::<JSObjectRef>::new(),
            OptionalRef::<NameRef>::new(),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn string_length(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::construct_with_kind(
            ret,
            zone,
            PropertyAccessInfoKind::StringLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn string_wrapper_length(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::construct_with_kind(
            ret,
            zone,
            PropertyAccessInfoKind::StringWrapperLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn typed_array_length(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::construct_with_kind(
            ret,
            zone,
            PropertyAccessInfoKind::TypedArrayLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
        Self::set_elements_kind(ret, MapRef::elements_kind(&raw const receiver_map));
    }

    pub unsafe fn dictionary_data_field(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        Self::construct_with_kind_and_dictionary_index(
            ret,
            zone,
            PropertyAccessInfoKind::DictionaryDataField,
            holder,
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn dictionary_proto_data_constant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: JSObjectRef,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        Self::construct_with_kind_and_dictionary_index(
            ret,
            zone,
            PropertyAccessInfoKind::DictionaryProtoDataConstant,
            OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn dictionary_proto_accessor_constant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        constant: ObjectRef,
        api_holder: OptionalRef<JSObjectRef>,
        property_name: NameRef,
    ) {
        Self::construct_with_kind_and_constant(
            ret,
            zone,
            PropertyAccessInfoKind::DictionaryProtoAccessorConstant,
            holder,
            OptionalRef::<ObjectRef>::from_ref_object_ref(constant),
            api_holder,
            OptionalRef::<NameRef>::from_ref_name_ref(property_name),
            &mut ZoneVector::<MapRef>::with_list(
                initializer_list::<MapRef> {
                    __begin: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).kind = PropertyAccessInfoKind::Invalid;
        (*this).lookup_start_object_maps = ZoneVector::<MapRef>::new(zone);
        (*this).constant = OptionalRef::<ObjectRef>::new();
        (*this).holder = OptionalRef::<JSObjectRef>::new();
        (*this).api_holder = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map = OptionalRef::<MapRef>::new();
        (*this).field_index = FieldIndex::new();
        (*this).field_representation = Representation::none();
        (*this).field_type = Type::none();
        (*this).field_owner_map = OptionalRef::<MapRef>::new();
        (*this).field_map = OptionalRef::<MapRef>::new();
        (*this).dictionary_index = InternalIndex::not_found();
        (*this).name = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn construct_with_kind(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfoKind,
        holder: OptionalRef<JSObjectRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
    ) {
        (*this).kind = kind;
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).lookup_start_object_maps, lookup_start_object_maps);
        (*this).constant = OptionalRef::<ObjectRef>::new();
        (*this).holder = holder;
        (*this).api_holder = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map = OptionalRef::<MapRef>::new();
        (*this).field_index = FieldIndex::new();
        (*this).field_representation = Representation::none();
        (*this).field_type = Type::none();
        (*this).field_owner_map = OptionalRef::<MapRef>::new();
        (*this).field_map = OptionalRef::<MapRef>::new();
        (*this).dictionary_index = InternalIndex::not_found();
        (*this).name = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn construct_with_kind_and_constant(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfoKind,
        holder: OptionalRef<JSObjectRef>,
        constant: OptionalRef<ObjectRef>,
        api_holder: OptionalRef<JSObjectRef>,
        name: OptionalRef<NameRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
    ) {
        (*this).kind = kind;
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).lookup_start_object_maps, lookup_start_object_maps);
        (*this).constant = constant;
        (*this).holder = holder;
        (*this).api_holder = api_holder;
        (*this).unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map = OptionalRef::<MapRef>::new();
        (*this).field_index = FieldIndex::new();
        (*this).field_representation = Representation::none();
        (*this).field_type = Type::any();
        (*this).field_owner_map = OptionalRef::<MapRef>::new();
        (*this).field_map = OptionalRef::<MapRef>::new();
        (*this).dictionary_index = InternalIndex::not_found();
        (*this).name = name;
    }

    pub unsafe fn construct_with_kind_and_kind(
        this: *mut Self,
        kind: PropertyAccessInfoKind,
        holder: OptionalRef<JSObjectRef>,
        transition_map: OptionalRef<MapRef>,
        field_index: FieldIndex,
        field_representation: Representation,
        field_type: Type,
        field_owner_map: MapRef,
        field_map: OptionalRef<MapRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
        unrecorded_dependencies: *mut ZoneVector<*const CompilationDependency>,
    ) {
        (*this).kind = kind;
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).lookup_start_object_maps, lookup_start_object_maps);
        (*this).constant = OptionalRef::<ObjectRef>::new();
        (*this).holder = holder;
        (*this).api_holder = OptionalRef::<JSObjectRef>::new();
        ZoneVector::<*const CompilationDependency>::construct_move(
            &raw mut (*this).unrecorded_dependencies,
            unrecorded_dependencies,
        );
        (*this).transition_map = transition_map;
        (*this).field_index = field_index;
        (*this).field_representation = field_representation;
        (*this).field_type = field_type;
        (*this).field_owner_map = OptionalRef::<MapRef>::from_ref_map_ref(field_owner_map);
        (*this).field_map = field_map;
        (*this).dictionary_index = InternalIndex::not_found();
        (*this).name = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn construct_with_kind_and_dictionary_index(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfoKind,
        holder: OptionalRef<JSObjectRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        (*this).kind = kind;
        ZoneVector::<MapRef>::construct_copy(&raw mut (*this).lookup_start_object_maps, lookup_start_object_maps);
        (*this).constant = OptionalRef::<ObjectRef>::new();
        (*this).holder = holder;
        (*this).api_holder = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map = OptionalRef::<MapRef>::new();
        (*this).field_index = FieldIndex::new();
        (*this).field_representation = Representation::none();
        (*this).field_type = Type::any();
        (*this).field_owner_map = OptionalRef::<MapRef>::new();
        (*this).field_map = OptionalRef::<MapRef>::new();
        (*this).dictionary_index = dictionary_index;
        (*this).name = OptionalRef::<NameRef>::from_ref_name_ref(name);
    }
}

pub unsafe fn optional_ref_equals_js_object_ref(lhs: OptionalRef<JSObjectRef>, rhs: OptionalRef<JSObjectRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(
        ArrowOperatorHelper::<JSObjectRef>::arrow(&mut lhs.arrow()) as *const ObjectRef,
        rhs.value().base.base.base,
    )
}

pub unsafe fn optional_ref_equals_map_ref(lhs: OptionalRef<MapRef>, rhs: OptionalRef<MapRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(ArrowOperatorHelper::<MapRef>::arrow(&mut lhs.arrow()) as *const ObjectRef, rhs.value().base.base)
}

pub unsafe fn optional_ref_equals_object_ref(lhs: OptionalRef<ObjectRef>, rhs: OptionalRef<ObjectRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(ArrowOperatorHelper::<ObjectRef>::arrow(&mut lhs.arrow_object_ref()), rhs.value_object_ref())
}

pub unsafe fn append_vector<T: Copy>(dst: *mut ZoneVector<T>, src: *const ZoneVector<T>) {
    ZoneVector::<T>::insert_ptr(
        dst,
        ZoneVector::<T>::end(dst),
        ZoneVector::<T>::begin_const(src),
        ZoneVector::<T>::end_const(src),
    );
}

impl PropertyAccessInfo {
    pub unsafe fn merge(this: *mut Self, that: *const Self, access_mode: AccessMode, zone: *mut Zone) -> bool {
        if (*this).kind != (*that).kind {
            return false;
        }
        if !optional_ref_equals_js_object_ref((*this).holder, (*that).holder) {
            return false;
        }
        match (*this).kind {
            PropertyAccessInfoKind::Invalid => true,
            PropertyAccessInfoKind::DataField | PropertyAccessInfoKind::FastDataConstant => {
                // Check if we actually access the same field (we use the
                // get_field_access_stub_key method here just like the ICs do
                // since that way we only compare the relevant bits of the
                // field indices).
                if (*this).field_index.get_field_access_stub_key() != (*that).field_index.get_field_access_stub_key() {
                    return false;
                }
                match access_mode {
                    AccessMode::Has | AccessMode::Load => {
                        if !(*this).field_representation.equals((*that).field_representation) {
                            if (*this).field_representation.is_double() || (*that).field_representation.is_double() {
                                return false;
                            }
                            (*this).field_representation = Representation::tagged();
                        }
                        if !optional_ref_equals_map_ref((*this).field_map, (*that).field_map) {
                            (*this).field_map = OptionalRef::<MapRef>::new();
                        }
                    }
                    AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => {
                        // For stores, the field map and field representation information
                        // must match exactly, otherwise we cannot merge the stores. We
                        // also need to make sure that in case of transitioning stores,
                        // the transition targets match.
                        if !optional_ref_equals_map_ref((*this).field_map, (*that).field_map)
                            || !(*this).field_representation.equals((*that).field_representation)
                            || !optional_ref_equals_map_ref((*this).transition_map, (*that).transition_map)
                        {
                            return false;
                        }
                    }
                }
                (*this).field_type = Type::union_((*this).field_type, (*that).field_type, zone);
                append_vector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps,
                    &raw const (*that).lookup_start_object_maps,
                );
                append_vector::<*const CompilationDependency>(
                    &raw mut (*this).unrecorded_dependencies,
                    &raw const (*that).unrecorded_dependencies,
                );
                true
            }
            PropertyAccessInfoKind::DictionaryProtoAccessorConstant | PropertyAccessInfoKind::FastAccessorConstant => {
                // Check if we actually access the same constant.
                if !optional_ref_equals_object_ref((*this).constant, (*that).constant) {
                    return false;
                }
                append_vector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps,
                    &raw const (*that).lookup_start_object_maps,
                );
                true
            }
            PropertyAccessInfoKind::DictionaryProtoDataConstant => {
                if (*this).dictionary_index.ne((*that).dictionary_index) {
                    return false;
                }
                append_vector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps,
                    &raw const (*that).lookup_start_object_maps,
                );
                true
            }
            PropertyAccessInfoKind::DictionaryDataField => {
                if (*this).dictionary_index.ne((*that).dictionary_index) {
                    return false;
                }
                append_vector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps,
                    &raw const (*that).lookup_start_object_maps,
                );
                true
            }
            PropertyAccessInfoKind::NotFound
            | PropertyAccessInfoKind::StringLength
            | PropertyAccessInfoKind::StringWrapperLength => {
                append_vector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps,
                    &raw const (*that).lookup_start_object_maps,
                );
                true
            }
            PropertyAccessInfoKind::TypedArrayLength => eq_object_ref(
                (*ZoneVector::<MapRef>::index(&raw mut (*this).lookup_start_object_maps, 0)).base.base,
                (*ZoneVector::<MapRef>::index_const(&raw const (*that).lookup_start_object_maps, 0)).base.base,
            ),
            PropertyAccessInfoKind::ModuleExport => false,
        }
    }

    pub unsafe fn get_const_field_info(this: *const Self) -> ConstFieldInfo {
        if Self::is_fast_data_constant(this) {
            ConstFieldInfo::with_owner_map((*this).field_owner_map.deref())
        } else {
            ConstFieldInfo::none()
        }
    }
}

impl AccessInfoFactory {
    pub unsafe fn construct(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).broker = broker;
        (*this).type_cache = TypeCache::get();
        (*this).zone = zone;
    }

    pub unsafe fn object_may_have_elements(this: *const Self, obj: JSObjectRef, map: MapRef) -> bool {
        if is_custom_elements_receiver_instance_type(MapRef::instance_type(&raw const map)) {
            return true;
        }
        // Ruled out by non-"custom elements" receiver type:
        if MapRef::is_extensible(&raw const map) {
            return true;
        }
        // When the map is not extensible (as we just checked), an empty elements
        // array will always remain empty.
        let elements = JSObjectRef::elements(&raw const obj, Self::broker(this), RELAXED_LOAD);
        if !elements.has_value() {
            return true;
        }
        ne(elements.value().base.base, JSHeapBroker::empty_fixed_array(Self::broker(this)).base.base.base)
            && ne(elements.value().base.base, JSHeapBroker::empty_slow_element_dictionary(Self::broker(this)).base)
    }

    pub unsafe fn object_may_have_own_properties(this: *const Self, obj: JSObjectRef, map: MapRef) -> bool {
        if is_special_receiver_instance_type(MapRef::instance_type(&raw const map)) {
            return true;
        }
        // Ruled out by non-"special" receiver type:
        if MapRef::is_extensible(&raw const map) {
            return true;
        }
        // When the map is not extensible (as we just checked), an empty property
        // backing store will always remain empty.
        if MapRef::is_dictionary_map(&raw const map) {
            let dict = JSReceiver::property_dictionary(
                JSObjectRef::object(&raw const obj).arrow().arrow() as *const JSReceiver
            );
            HashTableBase::number_of_elements(dict.arrow() as *const HashTableBase) > 0
        } else {
            MapRef::number_of_own_descriptors(&raw const map) > 0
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
    pub unsafe fn object_is_suitable_proxy_target(
        this: *const Self,
        key_type: AccessInfoFactoryKeyType,
        obj: JSObjectRef,
    ) -> bool {
        let map = HeapObjectRef::map(&raw const obj.base.base, Self::broker(this));
        // If the object is empty and frozen, it is statically guaranteed to remain
        // that way, satisfying the fast path's requirements.
        if !Self::object_may_have_elements(this, obj, map)
            && (matches!(key_type, AccessInfoFactoryKeyType::Index)
                || !Self::object_may_have_own_properties(this, obj, map))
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
        if !is_custom_elements_receiver_instance_type(MapRef::instance_type(&raw const map))
            && MapRef::is_stable(&raw const map)
            && MapRef::number_of_own_descriptors(&raw const map) == 0
            && is_fast_elements_kind(MapRef::elements_kind(&raw const map))
        {
            CompilationDependencies::depend_on_stable_map(Self::dependencies(this), map);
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
        ret: *mut optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>,
        this: *const Self,
        map: MapRef,
        access_mode: AccessMode,
    ) {
        if MapRef::can_inline_element_access(&raw const map) {
            {
                rt::local!(t, ElementAccessInfo);
                let t_2: [MapRef; 1] = [map];
                let mut t_3 = ZoneVector::<MapRef>::with_list(
                    initializer_list::<MapRef> { __begin: &raw const t_2 as *const MapRef, __size: 1 },
                    Self::zone(this),
                );
                ElementAccessInfo::construct(t, &raw mut t_3, MapRef::elements_kind(&raw const map), Self::zone(this));
                optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::construct_from_v(ret, t);
            }
            return;
        }
        if MapRef::is_any_wasm_object_map(&raw const map) && matches!(access_mode, AccessMode::Load | AccessMode::Store)
        {
            // See if there is a Proxy on the prototype chain that will handle
            // element accesses.
            let mut prototype = MapRef::prototype(&raw const map, Self::broker(this));
            let mut prototypes_may_have_properties = false;
            loop {
                if ObjectRef::is_null(&raw const prototype.base) {
                    *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                    return;
                }
                let proto_map = HeapObjectRef::map(&raw const prototype, Self::broker(this));
                if MapRef::is_access_check_needed(&raw const proto_map) {
                    *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                    return;
                }
                if MapRef::is_js_object_map(&raw const proto_map) {
                    // Any regular prototypes on the chain must be guaranteed not to have
                    // or later acquire any elements. We need to require this for both
                    // indexed and named mode.
                    if Self::object_may_have_elements(
                        this,
                        ObjectRef::as_js_object(&raw const prototype.base),
                        proto_map,
                    ) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    // If the Proxy trap we'll find later (see reads of
                    // {prototypes_may_have_properties}) supports named properties, we'll
                    // need to know whether prototypes contained any named properties.
                    prototypes_may_have_properties = prototypes_may_have_properties
                        || Self::object_may_have_own_properties(
                            this,
                            ObjectRef::as_js_object(&raw const prototype.base),
                            proto_map,
                        );
                    // This prototype is okay. Continue walking the chain.
                    prototype = MapRef::prototype(&raw const proto_map, Self::broker(this));
                    continue;
                }
                if MapRef::is_js_proxy_map(&raw const proto_map) {
                    let proxy = ObjectRef::as_js_proxy(&raw const prototype.base);
                    if JSProxyRef::is_revocable(&raw const proxy) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    // Check the "handler". We do this first because the specific trap
                    // function we find determines what to require from the "target".
                    let maybe_handler = JSProxyRef::get_handler(&raw const proxy, Self::broker(this));
                    if !maybe_handler.has_value() {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    if !ObjectRef::is_js_object(ArrowOperatorHelper::<ObjectRef>::arrow(
                        &mut maybe_handler.arrow_object_ref(),
                    )) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let handler = ObjectRef::as_js_object(&maybe_handler.value_object_ref());
                    let handler_map = HeapObjectRef::map(&raw const handler.base.base, Self::broker(this));
                    // We could implement support for dictionary-mode or unstable handlers,
                    // but it's probably not worth it.
                    if MapRef::is_dictionary_map(&raw const handler_map) || !MapRef::is_stable(&raw const handler_map) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let trap_name = (if matches!(access_mode, AccessMode::Load) {
                        JSHeapBroker::get_string(Self::broker(this))
                    } else {
                        JSHeapBroker::set_string(Self::broker(this))
                    })
                    .base
                    .base;
                    rt::local!(
                        PropertyAccessInfo,
                        trap_info = JSHeapBroker::get_property_access_info(
                            Self::broker(this),
                            handler_map,
                            trap_name,
                            AccessMode::Load,
                            OptionalRef::<ObjectRef>::new()
                        )
                    );
                    if !PropertyAccessInfo::is_fast_data_constant(trap_info) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let repr = PropertyAccessInfo::field_representation(trap_info);
                    if !repr.is_heap_object() && !repr.is_tagged() {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let trap_holder = PropertyAccessInfo::holder(trap_info);
                    let trap_holder_ref: JSObjectRef =
                        if trap_holder.has_value() { trap_holder.value() } else { handler };
                    let trap = JSObjectRef::get_own_fast_constant_data_property(
                        &raw const trap_holder_ref,
                        Self::broker(this),
                        repr,
                        PropertyAccessInfo::field_index(trap_info),
                        Self::dependencies(this),
                    );
                    if !trap.has_value() {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let trap_value = trap.value_object_ref();
                    // Check that the trap is a Wasm function. We require that for spec
                    // compliance reasons: the JS-to-Wasm value conversion of parameters
                    // hides the fact that we're not emitting toString conversion operations
                    // for the property keys, which is in particular helpful when the
                    // Wasm function wants integer indices anyway.
                    if !ObjectRef::is_heap_object(&raw const trap_value) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    // Support for other callables is not implemented.
                    if !ObjectRef::is_js_function(&ObjectRef::as_heap_object(&raw const trap_value).base) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let sfi =
                        JSFunctionRef::shared(&ObjectRef::as_js_function(&raw const trap_value), Self::broker(this));
                    let trusted_data = SharedFunctionInfo::get_trusted_data_2(
                        SharedFunctionInfoRef::object(&raw const sfi).arrow().arrow(),
                        IsolateForSandbox::new::<LocalIsolate>(JSHeapBroker::local_isolate_or_isolate(Self::broker(
                            this,
                        ))),
                    );
                    let mut wasm_data = <Tagged<WasmExportedFunctionData>>::new();
                    if !try_cast_tagged_union::<
                        Union<Smi, TrustedObject>,
                        TaggedObject,
                        Tagged<WasmExportedFunctionData>,
                        WasmExportedFunctionData,
                        CastTraitsWasmExportedFunctionData,
                        (),
                    >(trusted_data, &raw mut wasm_data)
                    {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let wasm_signature = WasmInternalFunction::sig(
                        WasmFunctionData::internal(wasm_data.arrow() as *const WasmFunctionData).arrow(),
                    );
                    if Signature::<CanonicalValueType>::parameter_count(
                        wasm_signature as *const Signature<CanonicalValueType>,
                    ) < 2
                    {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let key_type = Signature::<CanonicalValueType>::get_param(
                        wasm_signature as *const Signature<CanonicalValueType>,
                        1,
                    );
                    // Check the "target".
                    let maybe_target = JSProxyRef::get_target(&raw const proxy, Self::broker(this));
                    if !maybe_target.has_value() {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    if !ObjectRef::is_js_object(ArrowOperatorHelper::<ObjectRef>::arrow(
                        &mut maybe_target.arrow_object_ref(),
                    )) {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    let target = ObjectRef::as_js_object(&maybe_target.value_object_ref());
                    if WASM_EXTERN_REF.base.eq_canonical_value_type(key_type) {
                        // If the prototypes would handle some keys, we cannot take the fast
                        // path, because it would let the trap handle all keys.
                        if prototypes_may_have_properties {
                            *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                            return;
                        }
                        if !Self::object_is_suitable_proxy_target(this, AccessInfoFactoryKeyType::String, target) {
                            *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                            return;
                        }
                    } else if WASM_I32.eq_canonical_value_type(key_type) {
                        if !Self::object_is_suitable_proxy_target(this, AccessInfoFactoryKeyType::Index, target) {
                            *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                            return;
                        }
                    } else {
                        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                        return;
                    }
                    // Finally: all good!
                    PropertyAccessInfo::record_dependencies(trap_info, Self::dependencies(this));
                    if trap_holder.has_value() {
                        CompilationDependencies::depend_on_stable_prototype_chains(
                            Self::dependencies(this),
                            PropertyAccessInfo::lookup_start_object_maps(trap_info),
                            WhereToStart::StartAtReceiver,
                            OptionalRef::<JSObjectRef>::from_ref_js_object_ref(trap_holder.value()),
                        );
                    } else {
                        CompilationDependencies::depend_on_stable_map(Self::dependencies(this), handler_map);
                    }
                    let string_keys = WASM_EXTERN_REF.base.eq_canonical_value_type(key_type);
                    {
                        rt::local!(
                            t = ElementAccessInfo::construct_with_map(
                                map,
                                trap_value,
                                target.base.base.base,
                                string_keys,
                                Self::zone(this)
                            )
                        );
                        optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::construct_from_v(ret, t);
                    }
                    return;
                }
                if MapRef::is_any_wasm_object_map(&raw const proto_map) {
                    // Wasm objects are opaque and frozen, so we can safely skip over them.
                    prototype = MapRef::prototype(&raw const proto_map, Self::broker(this));
                    continue;
                }
                // Nothing else can occur on prototype chains.
                unreachable!();
            }
        }
        *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
    }

    pub unsafe fn compute_element_access_infos(
        this: *const Self,
        feedback: *const ElementAccessFeedback,
        access_infos: *mut ZoneVector<ElementAccessInfo>,
    ) -> bool {
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(feedback));
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            // For polymorphic loads of similar elements kinds (i.e. all tagged or all
            // double), always use the "worst case" code without a transition.  This is
            // much faster than transitioning the elements to the worst case, trading a
            // TransitionElementsKind for a CheckMaps, avoiding mutation of the array.
            rt::object!(optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>, access_info = Self::consolidate_element_load(this, feedback));
            if OptionalStorageBaseElementAccessInfo::has_value_2(
                access_info as *const OptionalStorageBaseElementAccessInfo,
            ) {
                ZoneVector::<ElementAccessInfo>::push_back_3(
                    access_infos,
                    optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::deref_mut_2(access_info),
                );
                return true;
            }
        }
        let range = ElementAccessFeedback::transition_groups(feedback);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range),
        ) {
            let target = OptionalRef::<MapRef>::from_ref_map_ref(*ZoneVector::<MapRef>::front_const(group));
            rt::object!(optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>, access_info = Self::compute_element_access_info(this, target.value(), access_mode));
            if !OptionalStorageBaseElementAccessInfo::has_value_2(
                access_info as *const OptionalStorageBaseElementAccessInfo,
            ) {
                return false;
            }
            let mut i: usize = 1;
            while i < ZoneVector::<MapRef>::size(group) {
                'next: {
                    let map_ref = OptionalRef::<MapRef>::from_ref_map_ref(*ZoneVector::<MapRef>::index_const(group, i));
                    if !map_ref.has_value() {
                        break 'next;
                    }
                    ElementAccessInfo::add_transition_source(
                        optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::arrow_mut(access_info),
                        map_ref.value(),
                    );
                }
                i += 1;
            }
            ZoneVector::<ElementAccessInfo>::push_back_3(
                access_infos,
                optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::deref_mut_2(access_info),
            );
        }
        true
    }

    pub unsafe fn compute_data_field_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        map: MapRef,
        name: NameRef,
        holder: OptionalRef<JSObjectRef>,
        descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        // TODO(jgruber,v8:7790): Use DescriptorArrayRef instead.
        let descriptors = DirectHandle::<DescriptorArray>::from_handle(DescriptorArrayRef::object(
            &MapRef::instance_descriptors(&raw const map, Self::broker(this)),
        ));
        let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), descriptor);
        let details_representation = details.representation();
        if details_representation.is_none() {
            // The ICs collect feedback in PREMONOMORPHIC state already,
            // but at this point the {receiver_map} might still contain
            // fields for which the representation has not yet been
            // determined by the runtime. So we need to catch this case
            // here and fall back to use the regular IC logic instead.
            Self::invalid(ret, this);
            return;
        }
        let field_index = FieldIndex::for_details(MapRef::object(&raw const map).deref(), details);
        // Private brands are used when loading private methods, which are stored in a
        // BlockContext, an internal object.
        let mut field_type: Type = if Name::is_private_brand(NameRef::object(&raw const name).arrow().arrow()) {
            Type::other_internal()
        } else {
            Type::non_internal()
        };
        let mut field_map = OptionalRef::<MapRef>::new();
        let mut unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(Self::zone(this));
        let descriptors_field_type = JSHeapBroker::canonical_persistent_handle_field_type(
            Self::broker(this),
            DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), descriptor),
        );
        let descriptors_field_type_ref = try_make_ref_handle_object(
            Self::broker(this),
            Handle::<Object>::from_handle::<FieldType>(descriptors_field_type),
            FlagsFooEnum::new(),
        );
        if !descriptors_field_type_ref.has_value() {
            Self::invalid(ret, this);
            return;
        }
        // Note: find_field_owner may be called multiple times throughout one
        // compilation. This is safe since its result is fixed for a given map and
        // descriptor.
        let field_owner_map = MapRef::find_field_owner(&raw const map, Self::broker(this), descriptor);
        if details_representation.is_smi() {
            field_type = Type::signed_small();
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
        } else if details_representation.is_double() {
            field_type = (*(*this).type_cache).float64;
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
        } else if details_representation.is_heap_object() {
            if is_none(descriptors_field_type.deref_field_type()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC) };
                match access_mode {
                    AccessMode::Store | AccessMode::StoreInLiteral | AccessMode::Define => {
                        Self::invalid(ret, this);
                        return;
                    }
                    AccessMode::Load | AccessMode::Has => {}
                }
            }
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
            if is_class(descriptors_field_type.deref_field_type()) {
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = try_make_ref::<Map, MapRef>(
                    Self::broker(this),
                    FieldType::as_class(descriptors_field_type.deref_field_type()),
                    FlagsFooEnum::new(),
                );
                if !maybe_field_map.has_value() {
                    Self::invalid(ret, this);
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
        ZoneVector::<*const CompilationDependency>::push_back_move(
            &raw mut unrecorded_dependencies,
            &mut CompilationDependencies::field_type_dependency_off_the_record(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
                descriptors_field_type_ref.value_object_ref(),
            ),
        );
        let constness = MapRef::get_property_details(&raw const map, (*this).broker, descriptor).constness();
        if matches!(constness, PropertyConstness::Const) {
            let mut constness_dep = CompilationDependencies::field_constness_dependency_off_the_record(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
            );
            if constness_dep.to_bool() {
                ZoneVector::<*const CompilationDependency>::push_back(
                    &raw mut unrecorded_dependencies,
                    optional::<*const CompilationDependency>::deref_mut(&raw mut constness_dep),
                );
                PropertyAccessInfo::fast_data_constant(
                    ret,
                    Self::zone(this),
                    receiver_map,
                    &raw mut unrecorded_dependencies,
                    field_index,
                    details_representation,
                    field_type,
                    field_owner_map,
                    field_map,
                    holder,
                    OptionalRef::<MapRef>::new(),
                );
                return;
            }
            if !matches!(access_mode, AccessMode::Load | AccessMode::Has) {
                PropertyAccessInfo::invalid(ret, Self::zone(this));
                return;
            }
        }
        PropertyAccessInfo::data_field(
            ret,
            Self::broker(this),
            Self::zone(this),
            receiver_map,
            &raw mut unrecorded_dependencies,
            field_index,
            details_representation,
            field_type,
            field_owner_map,
            field_map,
            holder,
            OptionalRef::<MapRef>::new(),
        );
    }
}

pub unsafe fn accessor_access_info_helper(
    ret: *mut PropertyAccessInfo,
    isolate: *mut Isolate,
    zone: *mut Zone,
    broker: *mut JSHeapBroker,
    ai_factory: *const AccessInfoFactory,
    receiver_map: MapRef,
    name: NameRef,
    holder_map: MapRef,
    holder: OptionalRef<JSObjectRef>,
    access_mode: AccessMode,
    get_accessors: *mut function_2<Handle<Object>>,
) {
    let holder_instance_type = MapRef::instance_type(&raw const holder_map);
    if holder_instance_type == instance_types::JS_MODULE_NAMESPACE_TYPE
        || holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
    {
        let proto_info =
            DirectHandle::<PrototypeInfo>::from_handle(JSHeapBroker::canonical_persistent_handle::<PrototypeInfo>(
                broker,
                cast::<
                    TaggedUnion<UnionPrototypeInfoSmi, TaggedObject>,
                    Tagged<PrototypeInfo>,
                    PrototypeInfo,
                    UnionPrototypeInfoSmi,
                >(Map::prototype_info(MapRef::object(&raw const holder_map).arrow().arrow())),
            ));
        let module_namespace =
            DirectHandle::<JSModuleNamespace>::from_handle(JSHeapBroker::canonical_persistent_handle::<
                JSModuleNamespace,
            >(
                broker,
                cast::<
                    TaggedJSModuleNamespace,
                    Tagged<JSModuleNamespace>,
                    JSModuleNamespace,
                    Union<JSModuleNamespace, Undefined>,
                >(PrototypeInfo::module_namespace(proto_info.arrow().arrow().arrow())),
            ));
        // A deferred module namespace triggers synchronous evaluation of its
        // module on the first non-symbol property access. We can only fold the
        // access into a direct cell load once that module is already evaluated;
        // before then, the load must go through the slow path that triggers
        // evaluation. The evaluated state is monotonic (a module never leaves
        // Evaluated), so this remains valid for the lifetime of the optimized
        // code without an extra compilation dependency.
        if holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            && !matches!(
                Module::status(JSModuleNamespace::module(module_namespace.arrow().arrow().arrow()).arrow()),
                ModuleStatus::Evaluated
            )
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell = JSHeapBroker::canonical_persistent_handle::<Cell>(
            broker,
            cast::<TaggedObject, Tagged<Cell>, Cell, Object>(ObjectHashTableBase::<
                ObjectHashTable,
                ObjectHashTableShape,
            >::lookup_with_hash(
                Module::exports(JSModuleNamespace::module(module_namespace.arrow().arrow().arrow()).arrow()).arrow()
                    as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
                DirectHandle::<Object>::from_handle_name(NameRef::object(&raw const name)),
                Smi::to_int(Object::get_hash(TaggedObject::from_tagged_impl(
                    NameRef::object(&raw const name).deref().base.base,
                ))),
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
        if is_tdz_hole_object(Cell::value_with_relaxed_load_tag(cell.arrow().arrow(), RELAXED_LOAD)) {
            // This module has not been fully initialized yet.
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let cell_ref = try_make_ref_handle::<Cell, CellRef>(broker, cell, FlagsFooEnum::new());
        if !cell_ref.has_value() {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        PropertyAccessInfo::module_export(ret, zone, receiver_map, cell_ref.value(), holder);
        return;
    }
    if matches!(access_mode, AccessMode::Has) {
        // Has is not supported for dictionary mode objects.
        // has_property checks don't call getter/setters, existence is sufficient.
        PropertyAccessInfo::fast_accessor_constant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalRef::<ObjectRef>::new(),
            OptionalRef::<JSObjectRef>::new(),
        );
        return;
    }
    let maybe_accessors = DirectHandle::<Object>::from_handle(function_2::<Handle<Object>>::call(get_accessors));
    if !is_accessor_pair(maybe_accessors.deref_object()) {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let accessors = cast::<DirectHandle<Object>, DirectHandle<AccessorPair>, AccessorPair, Object>(maybe_accessors);
    let accessor = JSHeapBroker::canonical_persistent_handle_object(
        broker,
        if matches!(access_mode, AccessMode::Load) {
            AccessorPair::getter_with_acquire_load_tag(accessors.arrow().arrow().arrow(), ACQUIRE_LOAD)
        } else {
            AccessorPair::setter_with_acquire_load_tag(accessors.arrow().arrow().arrow(), ACQUIRE_LOAD)
        },
    );
    let accessor_ref = try_make_ref_handle_object(broker, accessor, FlagsFooEnum::new());
    if !accessor_ref.has_value() {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let mut api_holder_ref = OptionalRef::<JSObjectRef>::new();
    if !is_js_function(accessor.deref_object()) {
        rt::local!(
            CallOptimization,
            optimization =
                CallOptimization::construct::<LocalIsolate>(JSHeapBroker::local_isolate_or_isolate(broker), accessor)
        );
        if !CallOptimization::is_simple_api_call(optimization)
            || CallOptimization::is_cross_context_lazy_accessor_pair(
                optimization,
                NativeContextRef::object(&JSHeapBroker::target_native_context(broker)).deref(),
                MapRef::object(&raw const holder_map).deref(),
            )
        {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        let mut holder_lookup = HolderLookup::HolderNotFound;
        let api_holder = JSHeapBroker::canonical_persistent_handle_handle::<JSObject>(
            broker,
            CallOptimization::lookup_holder_of_expected_type::<LocalIsolate>(
                optimization,
                JSHeapBroker::local_isolate_or_isolate(broker),
                DirectHandle::<Map>::from_handle(MapRef::object(&raw const receiver_map)),
                &raw mut holder_lookup,
            ),
        );
        if matches!(holder_lookup, HolderLookup::HolderNotFound) {
            PropertyAccessInfo::invalid(ret, zone);
            return;
        }
        if !api_holder.base.is_null() {
            api_holder_ref = try_make_ref_handle::<JSObject, JSObjectRef>(broker, api_holder, FlagsFooEnum::new());
            if !api_holder_ref.has_value() {
                PropertyAccessInfo::invalid(ret, zone);
                return;
            }
        }
    }
    if matches!(access_mode, AccessMode::Load) {
        let mut cached_property_name =
            FunctionTemplateInfo::try_get_cached_property_name(isolate, accessor.deref_object());
        if cached_property_name.base.base.base.base.base.has_value() {
            let cached_property_name_ref = try_make_ref::<Name, NameRef>(
                broker,
                *optional::<Tagged<Name>>::value_mut(&raw mut cached_property_name),
                FlagsFooEnum::new(),
            );
            if cached_property_name_ref.has_value() {
                AccessInfoFactory::compute_property_access_info(
                    ret,
                    ai_factory,
                    holder_map,
                    cached_property_name_ref.value(),
                    access_mode,
                    OptionalRef::<ObjectRef>::from_nullopt_t(NULLOPT),
                );
                if !PropertyAccessInfo::is_invalid(ret) {
                    return;
                }
            }
        }
    }
    if MapRef::is_dictionary_map(&raw const holder_map) {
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
            OptionalRef::<ObjectRef>::from_ref_object_ref(accessor_ref.value_object_ref()),
            api_holder_ref,
        );
    }
}

impl AccessInfoFactory {
    pub unsafe fn compute_accessor_descriptor_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        holder_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        mut descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        let mut descriptors = JSHeapBroker::canonical_persistent_handle::<DescriptorArray>(
            Self::broker(this),
            Map::instance_descriptors_with_acquire_load_tag(
                MapRef::object(&raw const holder_map).arrow().arrow(),
                ACQUIRE_LOAD,
            ),
        );
        let get_accessors = ComputeAccessorDescriptorAccessInfoClosure {
            this_: this,
            descriptors: &raw mut descriptors,
            descriptor: &raw mut descriptor,
        };
        {
            rt::temp!(t, function_2<Handle<Object>>);
            accessor_access_info_helper(
                ret,
                Self::isolate(this),
                Self::zone(this),
                Self::broker(this),
                this,
                receiver_map,
                name,
                holder_map,
                holder,
                access_mode,
                {
                    function_2::<Handle<Object>>::construct::<ComputeAccessorDescriptorAccessInfoClosure>(
                        t.p(),
                        get_accessors,
                    );
                    t.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeAccessorDescriptorAccessInfoClosure {
    pub this_: *const AccessInfoFactory,
    pub descriptors: *mut Handle<DescriptorArray>,
    pub descriptor: *mut InternalIndex,
}

impl ComputeAccessorDescriptorAccessInfoClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle<Object> {
        JSHeapBroker::canonical_persistent_handle_object(
            AccessInfoFactory::broker((*this).this_),
            DescriptorArray::get_strong_value((*(*this).descriptors).arrow().arrow(), *(*this).descriptor),
        )
    }
}

impl Call<Handle<Object>, 0> for ComputeAccessorDescriptorAccessInfoClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Handle<Object> { ComputeAccessorDescriptorAccessInfoClosure::call(this) }
}

impl AccessInfoFactory {
    pub unsafe fn compute_dictionary_proto_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        mut holder: JSObjectRef,
        mut dictionary_index: InternalIndex,
        access_mode: AccessMode,
        details: PropertyDetails,
    ) {
        check!(false, c"V8_DICT_PROPERTY_CONST_TRACKING_BOOL");
        // We can only inline accesses to constant properties.
        if !matches!(details.constness(), PropertyConstness::Const) {
            Self::invalid(ret, this);
            return;
        }
        if matches!(details.kind(), PropertyKind::Data) {
            PropertyAccessInfo::dictionary_proto_data_constant(
                ret,
                Self::zone(this),
                receiver_map,
                holder,
                dictionary_index,
                name,
            );
            return;
        }
        let get_accessors = ComputeDictionaryProtoAccessInfoClosure {
            this_: this,
            holder: &raw mut holder,
            dictionary_index: &raw mut dictionary_index,
        };
        {
            rt::temp!(t, function_2<Handle<Object>>);
            accessor_access_info_helper(
                ret,
                Self::isolate(this),
                Self::zone(this),
                Self::broker(this),
                this,
                receiver_map,
                name,
                HeapObjectRef::map(&raw const holder.base.base, Self::broker(this)),
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder),
                access_mode,
                {
                    function_2::<Handle<Object>>::construct::<ComputeDictionaryProtoAccessInfoClosure>(
                        t.p(),
                        get_accessors,
                    );
                    t.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeDictionaryProtoAccessInfoClosure {
    pub this_: *const AccessInfoFactory,
    pub holder: *mut JSObjectRef,
    pub dictionary_index: *mut InternalIndex,
}

impl ComputeDictionaryProtoAccessInfoClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle<Object> {
        JSObject::dictionary_property_at(
            AccessInfoFactory::isolate((*this).this_),
            DirectHandle::<JSObject>::from_handle(JSObjectRef::object((*this).holder)),
            *(*this).dictionary_index,
        )
    }
}

impl Call<Handle<Object>, 0> for ComputeDictionaryProtoAccessInfoClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> Handle<Object> { ComputeDictionaryProtoAccessInfoClosure::call(this) }
}

impl AccessInfoFactory {
    pub unsafe fn try_load_property_details(
        this: *const Self,
        map: MapRef,
        maybe_holder: OptionalRef<JSObjectRef>,
        name: NameRef,
        index_out: *mut InternalIndex,
        details_out: *mut PropertyDetails,
    ) -> bool {
        if MapRef::is_dictionary_map(&raw const map) {
            if !maybe_holder.has_value() {
                // TODO(v8:11457) In this situation, we have a dictionary mode prototype
                // as a receiver. Consider other means of obtaining the holder in this
                // situation.

                // Without the holder, we can't get the property details.
                return false;
            }
            let holder = DirectHandle::<JSObject>::from_handle(JSObjectRef::object(
                ArrowOperatorHelper::<JSObjectRef>::arrow(&mut maybe_holder.arrow()),
            ));
            let dict = JSReceiver::property_dictionary(holder.arrow().arrow().arrow() as *const JSReceiver);
            *index_out = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
                DirectHandle<Name>,
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                BaseNameDictionaryShape,
                BaseNameDictionaryShape,
            >(
                dict.arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                Self::isolate(this),
                DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
            );
            if (*index_out).is_found() {
                *details_out = Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(
                    dict.arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                    *index_out,
                );
            }
        } else if is_wasm_object(MapRef::instance_type(&raw const map)) {
            // Skip to prototypes.
            return true;
        } else {
            let descriptors =
                DescriptorArrayRef::object(&MapRef::instance_descriptors(&raw const map, Self::broker(this))).deref();
            *index_out = DescriptorArray::search_map(
                descriptors.arrow(),
                NameRef::object(&raw const name).deref(),
                MapRef::object(&raw const map).deref(),
                true,
            );
            if (*index_out).is_found() {
                *details_out = DescriptorArray::get_details(descriptors.arrow(), *index_out);
            }
        }
        true
    }
}

pub unsafe fn try_compute_dictionary_data_field_access_info(
    ret: *mut PropertyAccessInfo,
    zone: *mut Zone,
    map: MapRef,
    name: NameRef,
    handler: OptionalRef<ObjectRef>,
) {
    if !handler.has_value()
        || !ObjectRef::is_smi(ArrowOperatorHelper::<ObjectRef>::arrow(&mut handler.arrow_object_ref()))
    {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    // Receiver map must be a standard JSObject without access checks or
    // interceptors.
    if !MapRef::is_dictionary_map(&raw const map)
        || !MapRef::is_js_object_map(&raw const map)
        || MapRef::is_js_global_object_map(&raw const map)
        || MapRef::is_access_check_needed(&raw const map)
        || MapRef::has_named_interceptor(&raw const map)
    {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let smi_handler = cast::<TaggedObject, TaggedSmi, Smi, Object>(
        ObjectRef::object(ArrowOperatorHelper::<ObjectRef>::arrow(&mut handler.arrow_object_ref())).deref_object(),
    );
    let smi_value = smi_handler.value();
    if !matches!(LoadHandler::get_handler_kind(smi_handler), LoadHandlerKind::Normal)
        || !BitFieldBool6U32::decode::<{ BitFieldBool6U32::MASK_BOOL }>(smi_value as u32)
    {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    let index =
        BitFieldU32_7_23::decode_u32_3::<{ BitFieldU32_7_23::MASK_U32 }, { BIT_FIELD_SHIFT_7 }>(smi_value as u32);
    if index == BitFieldU32_7_23::MAX {
        PropertyAccessInfo::invalid(ret, zone);
        return;
    }
    PropertyAccessInfo::dictionary_data_field(
        ret,
        zone,
        map,
        OptionalRef::<JSObjectRef>::new(),
        InternalIndex::new(index as usize),
        name,
    );
}

impl AccessInfoFactory {
    pub unsafe fn compute_property_access_info(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        mut map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalRef<ObjectRef>,
    ) {
        check!(NameRef::is_unique_name(&raw const name), c"name.IsUniqueName()");
        // Dictionary property const tracking is unsupported with concurrent inlining.
        check!(!false, c"!V8_DICT_PROPERTY_CONST_TRACKING_BOOL");
        rt::object!(mumd_scope = MapUpdaterGuardIfNeeded::construct(Self::broker(this)));
        if matches!(access_mode, AccessMode::Load) {
            try_compute_dictionary_data_field_access_info(ret, Self::zone(this), map, name, handler);
            if !PropertyAccessInfo::is_invalid(ret) {
                return;
            }
        }
        if matches!(access_mode, AccessMode::Has) && !MapRef::is_js_receiver_map(&raw const map) {
            Self::invalid(ret, this);
            return;
        }
        // Check if it is safe to inline property access for the {map}.
        if !can_inline_property_access(map, access_mode) {
            Self::invalid(ret, this);
            return;
        }
        // We support fast inline cases for certain JSObject getters.
        if matches!(access_mode, AccessMode::Load | AccessMode::Has) {
            Self::lookup_special_field_accessor(ret, this, map, name);
            if !PropertyAccessInfo::is_invalid(ret) {
                return;
            }
        }
        // Only relevant if V8_DICT_PROPERTY_CONST_TRACKING enabled.
        let dictionary_prototype_on_chain = false;
        let fast_mode_prototype_on_chain = false;
        // Remember the receiver map. We use {map} as loop variable.
        let receiver_map = map;
        let mut holder = OptionalRef::<JSObjectRef>::new();
        // Perform the implicit ToObject for primitives here.
        // Implemented according to ES6 section 7.3.2 GetV (V, P).
        // Note: Keep sync'd with
        // CompilationDependencies::depend_on_stable_prototype_chains.
        if MapRef::is_primitive_map(&raw const receiver_map) {
            let constructor = NativeContextRef::get_constructor_function(
                &JSHeapBroker::target_native_context(Self::broker(this)),
                Self::broker(this),
                receiver_map,
            );
            if !constructor.has_value() {
                Self::invalid(ret, this);
                return;
            }
            map = JSFunctionRef::initial_map(
                ArrowOperatorHelper::<JSFunctionRef>::arrow(&mut constructor.arrow()),
                Self::broker(this),
            );
        }
        loop {
            let mut details = PropertyDetails::empty(PropertyCellType::NoCell);
            let mut index = InternalIndex::not_found();
            if !Self::try_load_property_details(this, map, holder, name, &raw mut index, &raw mut details) {
                Self::invalid(ret, this);
                return;
            }
            if index.is_found() {
                if is_any_store(access_mode) {
                    // Don't bother optimizing stores to read-only properties.
                    if details.is_read_only() {
                        Self::invalid(ret, this);
                        return;
                    }
                    if matches!(details.kind(), PropertyKind::Data) && holder.has_value() {
                        // This is a store to a property not found on the receiver but on a
                        // prototype. According to ES6 section 9.1.9 [[Set]], we need to
                        // create a new data property on the receiver. We can still optimize
                        // if such a transition already exists.
                        Self::lookup_transition(ret, this, receiver_map, name, holder, NONE);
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
                        Self::invalid(ret, this);
                        return;
                    }
                }
                if MapRef::is_dictionary_map(&raw const map) {
                    if fast_mode_prototype_on_chain {
                        // TODO(v8:11248) While the work on dictionary mode prototypes is in
                        // progress, we may still see fast mode objects on the chain prior to
                        // reaching a dictionary mode prototype holding the property . Due to
                        // this only being an intermediate state, we don't stupport these kind
                        // of heterogenous prototype chains.
                        Self::invalid(ret, this);
                        return;
                    }
                    // try_load_property_details only succeeds if we know the holder.
                    Self::compute_dictionary_proto_access_info(
                        ret,
                        this,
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
                    Self::invalid(ret, this);
                    return;
                }
                if matches!(access_mode, AccessMode::Load) && holder.has_value() {
                    Self::lookup_special_field_accessor_in_holder(
                        ret,
                        this,
                        receiver_map,
                        name,
                        holder.deref(),
                        details,
                        index,
                    );
                    if !PropertyAccessInfo::is_invalid(ret) {
                        return;
                    }
                }
                if matches!(details.location(), PropertyLocation::Field) {
                    if matches!(details.kind(), PropertyKind::Data) {
                        Self::compute_data_field_access_info(
                            ret,
                            this,
                            receiver_map,
                            map,
                            name,
                            holder,
                            index,
                            access_mode,
                        );
                        return;
                    } else {
                        // TODO(turbofan): Add support for general accessors?
                        Self::invalid(ret, this);
                        return;
                    }
                } else {
                    Self::compute_accessor_descriptor_access_info(
                        ret,
                        this,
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
            // Don't search on the prototype chain for special indices in case of
            // integer indexed exotic objects (see ES6 section 9.4.5).
            if MapRef::is_js_typed_array_map(&raw const map) && ObjectRef::is_string(&raw const name.base.base) {
                let name_str = ObjectRef::as_string(&raw const name.base.base);
                rt::object!(
                    access_guard = SharedStringAccessGuardIfNeeded::construct_with_str(
                        StringRef::object(&raw const name_str).deref(),
                        JSHeapBroker::local_isolate_or_isolate(Self::broker(this))
                    )
                );
                if is_special_index_with_access_guard(StringRef::object(&raw const name_str).deref(), access_guard) {
                    Self::invalid(ret, this);
                    return;
                }
            }
            // Don't search on the prototype when storing in literals, or performing a
            // Define operation
            if matches!(access_mode, AccessMode::StoreInLiteral | AccessMode::Define) {
                let mut attrs = NONE;
                if Name::is_any_private(NameRef::object(&raw const name).arrow().arrow()) {
                    // When PrivateNames are added to an object, they are by definition
                    // non-enumerable.
                    attrs = DONT_ENUM;
                }
                Self::lookup_transition(ret, this, receiver_map, name, holder, attrs);
                return;
            }
            // Don't lookup private symbols on the prototype chain.
            if Name::is_any_private(NameRef::object(&raw const name).arrow().arrow()) {
                Self::invalid(ret, this);
                return;
            }
            // Walk up the prototype chain.
            // Load the map's prototype's map to guarantee that every time we use it,
            // we use the same Map.
            let prototype = MapRef::prototype(&raw const map, Self::broker(this));
            let map_prototype_map = HeapObjectRef::map(&raw const prototype, Self::broker(this));
            if !MapRef::is_js_object_map(&raw const map_prototype_map) {
                // Don't allow proxies on the prototype chain.
                if !ObjectRef::is_null(&raw const prototype.base) {
                    Self::invalid(ret, this);
                    return;
                }
                if dictionary_prototype_on_chain {
                    // TODO(v8:11248) See earlier comment about
                    // dictionary_prototype_on_chain. We don't support absent properties
                    // with dictionary mode prototypes on the chain, either. This is again
                    // just due to how we currently deal with dependencies for dictionary
                    // properties during finalization.
                    Self::invalid(ret, this);
                    return;
                }
                // Store to property not found on the receiver or any prototype, we need
                // to transition to a new data property.
                // Implemented according to ES6 section 9.1.9 [[Set]] (P, V, Receiver)
                if matches!(access_mode, AccessMode::Store) {
                    Self::lookup_transition(ret, this, receiver_map, name, holder, NONE);
                    return;
                }
                // The property was not found (access returns undefined or throws
                // depending on the language mode of the load operation.
                // Implemented according to ES6 section 9.1.8 [[Get]] (P, Receiver)
                PropertyAccessInfo::not_found(ret, Self::zone(this), receiver_map, holder);
                return;
            }
            check!(ObjectRef::is_js_object(&raw const prototype.base), c"prototype.IsJSObject()");
            holder =
                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(ObjectRef::as_js_object(&raw const prototype.base));
            map = map_prototype_map;
            if !can_inline_property_access(map, access_mode) {
                Self::invalid(ret, this);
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
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        access_infos: *mut ZoneVector<PropertyAccessInfo>,
        access_mode: AccessMode,
    ) {
        let mut merged_access_infos = ZoneVector::<PropertyAccessInfo>::new(Self::zone(this));
        {
            rt::local!(t = ZoneVector::<PropertyAccessInfo>::construct_copy(access_infos));
            Self::merge_property_access_infos(this, t, access_mode, &raw mut merged_access_infos);
        }
        if ZoneVector::<PropertyAccessInfo>::size(&raw const merged_access_infos) == 1 {
            let result = ZoneVector::<PropertyAccessInfo>::front(&raw mut merged_access_infos);
            if !PropertyAccessInfo::is_invalid(result) {
                PropertyAccessInfo::record_dependencies(result, Self::dependencies(this));
                PropertyAccessInfo::construct_copy(ret, result);
                return;
            }
        }
        Self::invalid(ret, this);
    }
}

impl PropertyAccessInfo {
    pub unsafe fn record_dependencies(this: *mut Self, dependencies: *mut CompilationDependencies) {
        for d in rt::values(
            ZoneVector::<*const CompilationDependency>::begin(&raw mut (*this).unrecorded_dependencies),
            ZoneVector::<*const CompilationDependency>::end(&raw mut (*this).unrecorded_dependencies),
        ) {
            CompilationDependencies::record_dependency(dependencies, d);
        }
        ZoneVector::<*const CompilationDependency>::clear(&raw mut (*this).unrecorded_dependencies);
    }
}

impl AccessInfoFactory {
    /// Merge as many of the given {infos} as possible and record any dependencies.
    /// Return false iff any of them was invalid, in which case no dependencies are
    /// recorded.
    /// TODO(neis): Make access_mode part of access info?
    pub unsafe fn finalize_property_access_infos(
        this: *const Self,
        access_infos: *mut ZoneVector<PropertyAccessInfo>,
        access_mode: AccessMode,
        result: *mut ZoneVector<PropertyAccessInfo>,
    ) -> bool {
        if ZoneVector::<PropertyAccessInfo>::empty(access_infos) {
            return false;
        }
        {
            rt::local!(t = ZoneVector::<PropertyAccessInfo>::construct_copy(access_infos));
            Self::merge_property_access_infos(this, t, access_mode, result);
        }
        for info in
            rt::each(ZoneVector::<PropertyAccessInfo>::begin(result), ZoneVector::<PropertyAccessInfo>::end(result))
        {
            if PropertyAccessInfo::is_invalid(info) {
                return false;
            }
        }
        for info in
            rt::each(ZoneVector::<PropertyAccessInfo>::begin(result), ZoneVector::<PropertyAccessInfo>::end(result))
        {
            PropertyAccessInfo::record_dependencies(info, Self::dependencies(this));
        }
        true
    }

    pub unsafe fn merge_property_access_infos(
        this: *const Self,
        infos: *mut ZoneVector<PropertyAccessInfo>,
        access_mode: AccessMode,
        result: *mut ZoneVector<PropertyAccessInfo>,
    ) {
        let mut it = ZoneVector::<PropertyAccessInfo>::begin(infos);
        let end = ZoneVector::<PropertyAccessInfo>::end(infos);
        while it != end {
            let mut merged = false;
            let mut ot = it.add(1);
            while ot != end {
                if PropertyAccessInfo::merge(ot, it, access_mode, Self::zone(this)) {
                    merged = true;
                    break;
                }
                ot = ot.add(1);
            }
            if !merged {
                ZoneVector::<PropertyAccessInfo>::push_back_3(result, it);
            }
            it = it.add(1);
        }
        check!(!ZoneVector::<PropertyAccessInfo>::empty(result), c"!result->empty()");
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSHeapBroker::isolate(Self::broker(this)) }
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
        return just::<ElementsKind>(this_kind);
    }
    if is_double_elements_kind(that_kind) == is_double_elements_kind(this_kind) {
        if is_more_general_elements_kind_transition(that_kind, this_kind) {
            return just::<ElementsKind>(this_kind);
        }
        if is_more_general_elements_kind_transition(this_kind, that_kind) {
            return just::<ElementsKind>(that_kind);
        }
    }
    nothing_elements_kind()
}

impl AccessInfoFactory {
    pub unsafe fn consolidate_element_load(
        ret: *mut optional_2<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>,
        this: *const Self,
        feedback: *const ElementAccessFeedback,
    ) {
        if ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(feedback)) {
            *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
            return;
        }
        let first_map = *ZoneVector::<MapRef>::front_const(ZoneVector::<ZoneVector<MapRef>>::front_const(
            ElementAccessFeedback::transition_groups(feedback),
        ));
        let instance_type = MapRef::instance_type(&raw const first_map);
        let mut elements_kind = MapRef::elements_kind(&raw const first_map);
        let mut maps = ZoneVector::<MapRef>::new(Self::zone(this));
        let range = ElementAccessFeedback::transition_groups(feedback);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range),
        ) {
            for map in rt::values(ZoneVector::<MapRef>::begin_const(group), ZoneVector::<MapRef>::end_const(group)) {
                if MapRef::instance_type(&raw const map) != instance_type
                    || !MapRef::can_inline_element_access(&raw const map)
                {
                    *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                    return;
                }
                if !Maybe::<ElementsKind>::to(
                    &generalize_elements_kind(elements_kind, MapRef::elements_kind(&raw const map)),
                    &raw mut elements_kind,
                ) {
                    *ret = optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::new();
                    return;
                }
                ZoneVector::<MapRef>::push_back(&raw mut maps, &raw const map);
            }
        }
        {
            rt::local!(t = ElementAccessInfo::construct(&raw mut maps, elements_kind, Self::zone(this)));
            optional_2::<ElementAccessInfo, OptionalMoveBaseElementAccessInfo>::construct_from_v(ret, t);
        }
    }

    pub unsafe fn lookup_special_field_accessor(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        map: MapRef,
        name: NameRef,
    ) {
        // Check for String::length field accessor.
        if MapRef::is_string_map(&raw const map) {
            if Name::equals_isolate(
                Self::isolate(this),
                DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                )),
            ) {
                PropertyAccessInfo::string_length(ret, Self::zone(this), map);
                return;
            }
            Self::invalid(ret, this);
            return;
        }
        if MapRef::is_js_primitive_wrapper_map(&raw const map)
            && (matches!(MapRef::elements_kind(&raw const map), ElementsKind::FAST_STRING_WRAPPER_ELEMENTS)
                || matches!(MapRef::elements_kind(&raw const map), ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS))
        {
            if Name::equals_isolate(
                Self::isolate(this),
                DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                )),
            ) {
                PropertyAccessInfo::string_wrapper_length(ret, Self::zone(this), map);
                return;
            }
        }
        // Check for special JSObject field accessors. Mirrors
        // Accessors::is_js_object_field_accessor, inlined here to use the snapshotted
        // MapRef instance type rather than reading the live Map.
        if MapRef::is_js_array_map(&raw const map)
            && !MapRef::is_dictionary_map(&raw const map)
            && Name::equals_isolate(
                Self::isolate(this),
                DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                )),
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
            if is_double_elements_kind(MapRef::elements_kind(&raw const map)) {
                field_type = (*(*this).type_cache).fixed_double_array_length_type;
                field_representation = Representation::smi();
            } else if is_fast_elements_kind(MapRef::elements_kind(&raw const map)) {
                field_type = (*(*this).type_cache).fixed_array_length_type;
                field_representation = Representation::smi();
            } else {
                field_type = (*(*this).type_cache).js_array_length_type;
            }
            // Special fields are always mutable.
            PropertyAccessInfo::data_field(
                ret,
                Self::broker(this),
                Self::zone(this),
                map,
                &mut ZoneVector::<*const CompilationDependency>::with_list(
                    initializer_list::<*const CompilationDependency>::new(),
                    Self::zone(this),
                ),
                field_index,
                field_representation,
                field_type,
                map,
                OptionalRef::<MapRef>::new(),
                OptionalRef::<JSObjectRef>::new(),
                OptionalRef::<MapRef>::new(),
            );
            return;
        }
        Self::invalid(ret, this);
    }

    pub unsafe fn lookup_special_field_accessor_in_holder(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        holder: JSObjectRef,
        details: PropertyDetails,
        index: InternalIndex,
    ) {
        // Check whether we're accessing the `length` property in a TypedArray
        // prototype.
        if (*V8_FLAGS.p()).typed_array_length_loading.to_bool()
            && MapRef::is_js_typed_array_map(&raw const receiver_map)
            && !MapRef::is_js_detached_typed_array_map(&raw const receiver_map)
            && !is_rab_gsab_typed_array_elements_kind(MapRef::elements_kind(&raw const receiver_map))
            && Name::equals_isolate(
                Self::isolate(this),
                DirectHandle::<Name>::from_handle(NameRef::object(&raw const name)),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::length_string(
                    Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>,
                )),
            )
            && matches!(details.location(), PropertyLocation::Descriptor)
        {
            let descriptors = Map::instance_descriptors_with_acquire_load_tag(
                MapRef::object(&HeapObjectRef::map(&raw const holder.base.base, (*this).broker)).arrow().arrow(),
                ACQUIRE_LOAD,
            );
            let maybe_accessors = DescriptorArray::get_strong_value(descriptors.arrow(), index);
            if is_accessor_pair(maybe_accessors) {
                let accessors = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(maybe_accessors);
                let maybe_getter = AccessorPair::getter_with_acquire_load_tag(accessors.arrow(), ACQUIRE_LOAD);
                let mut getter = <Tagged<JSFunction>>::new();
                if try_cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object, (), (), (), (), (), (), false>(
                    maybe_getter,
                    &raw mut getter,
                ) {
                    if SharedFunctionInfo::has_builtin_id(JSFunction::shared(getter.arrow()).arrow())
                        && SharedFunctionInfo::builtin_id(JSFunction::shared(getter.arrow()).arrow())
                            == builtin::TypedArrayPrototypeLength
                    {
                        if (*V8_FLAGS.p()).turbolev.to_bool()
                            || CompilationDependencies::depend_on_array_buffer_detaching_protector(
                                JSHeapBroker::dependencies((*this).broker),
                            )
                        {
                            // Maglev and Turbolev will add the ArrayBufferDetachingProtector
                            // dependency themselves and handle the case where they cannot do
                            // so. Turbofan doesn't.
                            CompilationDependencies::depend_on_stable_prototype_chain(
                                Self::dependencies(this),
                                receiver_map,
                                WhereToStart::StartAtPrototype,
                                OptionalRef::<JSObjectRef>::from_ref_js_object_ref(holder),
                            );
                            PropertyAccessInfo::typed_array_length(ret, Self::zone(this), receiver_map);
                            return;
                        }
                    }
                }
            }
        }
        Self::invalid(ret, this);
    }

    pub unsafe fn lookup_transition(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        map: MapRef,
        name: NameRef,
        holder: OptionalRef<JSObjectRef>,
        attrs: PropertyAttributes,
    ) {
        // Check if the {map} has a data transition with the given {name}.
        let transition = TransitionsAccessor::search_transition(
            &mut TransitionsAccessor::new(Self::isolate(this), MapRef::object(&raw const map).deref(), true),
            NameRef::object(&raw const name).deref(),
            PropertyKind::Data,
            attrs,
        );
        if transition.base.is_null() {
            Self::invalid(ret, this);
            return;
        }
        let maybe_transition_map = try_make_ref::<Map, MapRef>(Self::broker(this), transition, FlagsFooEnum::new());
        if !maybe_transition_map.has_value() {
            Self::invalid(ret, this);
            return;
        }
        let transition_map = maybe_transition_map.value();
        let number = Map::last_added(MapRef::object(&raw const transition_map).arrow().arrow());
        let descriptors = DirectHandle::<DescriptorArray>::from_handle(DescriptorArrayRef::object(
            &MapRef::instance_descriptors(&raw const transition_map, Self::broker(this)),
        ));
        let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), number);
        // Don't bother optimizing stores to read-only properties.
        if details.is_read_only() {
            Self::invalid(ret, this);
            return;
        }
        // TODO(bmeurer): Handle transition to data constant?
        if !matches!(details.location(), PropertyLocation::Field) {
            Self::invalid(ret, this);
            return;
        }
        let details_representation = details.representation();
        if details_representation.is_none() {
            Self::invalid(ret, this);
            return;
        }
        let field_index = FieldIndex::for_details(MapRef::object(&raw const transition_map).deref(), details);
        let mut field_type = Type::non_internal();
        let mut field_map = OptionalRef::<MapRef>::new();
        let mut unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(Self::zone(this));
        if details_representation.is_smi() {
            field_type = Type::signed_small();
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
        } else if details_representation.is_double() {
            field_type = (*(*this).type_cache).float64;
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
        } else if details_representation.is_heap_object() {
            // Extract the field type from the property details (make sure its
            // representation is tagged_pointer to reflect the heap object case).
            // TODO(jgruber,v8:7790): Use DescriptorArrayRef instead.
            let descriptors_field_type = JSHeapBroker::canonical_persistent_handle_field_type(
                Self::broker(this),
                DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), number),
            );
            let descriptors_field_type_ref = try_make_ref_handle_object(
                Self::broker(this),
                Handle::<Object>::from_handle::<FieldType>(descriptors_field_type),
                FlagsFooEnum::new(),
            );
            if !descriptors_field_type_ref.has_value() {
                Self::invalid(ret, this);
                return;
            }
            if is_none(descriptors_field_type.deref_field_type()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::FIELD_TYPES_CAN_BE_CLEARED_ON_GC) };
                Self::invalid(ret, this);
                return;
            }
            ZoneVector::<*const CompilationDependency>::push_back_move(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::field_representation_dependency_off_the_record(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
            if is_class(descriptors_field_type.deref_field_type()) {
                ZoneVector::<*const CompilationDependency>::push_back_move(
                    &raw mut unrecorded_dependencies,
                    &mut CompilationDependencies::field_type_dependency_off_the_record(
                        Self::dependencies(this),
                        transition_map,
                        transition_map,
                        number,
                        descriptors_field_type_ref.deref_object_ref(),
                    ),
                );
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = try_make_ref::<Map, MapRef>(
                    Self::broker(this),
                    FieldType::as_class(descriptors_field_type.deref_field_type()),
                    FlagsFooEnum::new(),
                );
                if !maybe_field_map.has_value() {
                    Self::invalid(ret, this);
                    return;
                }
                field_map = maybe_field_map;
                // field_type can only be inferred from field_map if it is stable and we
                // add a stability dependency. This happens on use in the access builder.
            }
        }
        ZoneVector::<*const CompilationDependency>::push_back_move(
            &raw mut unrecorded_dependencies,
            &mut CompilationDependencies::transition_dependency_off_the_record(
                Self::dependencies(this),
                transition_map,
            ),
        );
        // Transitioning stores *may* store to const fields. The resulting
        // data_constant access infos can be distinguished from later, i.e. redundant,
        // stores to the same constant field by the presence of a transition map.

        let constness = MapRef::get_property_details(&raw const transition_map, (*this).broker, number).constness();
        match constness {
            PropertyConstness::Const => {
                let mut constness_dep = CompilationDependencies::field_constness_dependency_off_the_record(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                );
                if constness_dep.to_bool() {
                    ZoneVector::<*const CompilationDependency>::push_back(
                        &raw mut unrecorded_dependencies,
                        optional::<*const CompilationDependency>::deref_mut(&raw mut constness_dep),
                    );
                    PropertyAccessInfo::fast_data_constant(
                        ret,
                        Self::zone(this),
                        map,
                        &raw mut unrecorded_dependencies,
                        field_index,
                        details_representation,
                        field_type,
                        transition_map,
                        field_map,
                        holder,
                        OptionalRef::<MapRef>::from_ref_map_ref(transition_map),
                    );
                    return;
                }
                PropertyAccessInfo::invalid(ret, Self::zone(this));
            }
            PropertyConstness::Mutable => {
                PropertyAccessInfo::data_field(
                    ret,
                    Self::broker(this),
                    Self::zone(this),
                    map,
                    &raw mut unrecorded_dependencies,
                    field_index,
                    details_representation,
                    field_type,
                    transition_map,
                    field_map,
                    holder,
                    OptionalRef::<MapRef>::from_ref_map_ref(transition_map),
                );
            }
        }
    }
}
