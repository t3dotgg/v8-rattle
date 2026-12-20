// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/access-info.cc, src/compiler/access-info.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_maybe::{Maybe, v8_Just_T_140_d378b, v8_Nothing_135_2a129};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_ElementAccessInfo_0,
    __optional_storage_base_ElementAccessInfo,
};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::bit_field::{BitField_bool_6_1, BitField_u32_7_23, base_kShift_0b8df};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::{kAcquireLoad, kRelaxedLoad, kStartAtPrototype, kStartAtReceiver};
use crate::src::compiler::compilation_dependencies::{CompilationDependencies, CompilationDependency};
use crate::src::compiler::heap_refs::{
    AccessMode, CellRef, DescriptorArrayRef, HeapObjectRef, IsAnyStore, IsDefiningStore, JSFunctionRef, JSObjectRef,
    JSProxyRef, MapRef, NameRef, NativeContextRef, ObjectRef, OptionalRef, OptionalRef_ArrowOperatorHelper,
    SharedFunctionInfoRef, StringRef, access_mode, op_eq, op_ne,
};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, JSHeapBroker_MapUpdaterGuardIfNeeded, TryMakeRef_Cell, TryMakeRef_JSObject,
    TryMakeRef_Map_Tagged_Map, TryMakeRef_Name_Tagged_Name, TryMakeRef_Object,
};
use crate::src::compiler::processed_feedback::{ElementAccessFeedback, KeyedAccessMode};
use crate::src::compiler::simplified_operator::ConstFieldInfo;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::type_cache::TypeCache;
use crate::src::copies::base::logging::CmpEQImpl_usize_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::ic::call_optimization::{CallOptimization, CallOptimization_HolderLookup};
use crate::src::ic::handler_configuration::{LoadHandler, load_handler_kind};
use crate::src::numbers::conversions::IsSpecialIndex_SharedStringAccessGuardIfNeeded_ref;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, TryCast_JSFunction_Object_Tagged, TryCast_d8c6, internal_Cast_T_SourceLocation_520_31341,
    internal_Cast_T_SourceLocation_520_7b03b, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::cell::Cell;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::dictionary::{Dictionary, NameDictionary, NameDictionaryShape};
use crate::src::objects::elements_kind::{
    ElementsKind, FAST_STRING_WRAPPER_ELEMENTS, GetHoleyElementsKind, IsDoubleElementsKind, IsFastElementsKind,
    IsHoleyElementsKind, IsMoreGeneralElementsKindTransition, IsRabGsabTypedArrayElementsKind, NO_ELEMENTS,
    SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::{FieldType, IsClass, IsNone};
use crate::src::objects::hash_table::{
    HashTable, HashTableBase, ObjectHashTable, ObjectHashTableBase, ObjectHashTableShape,
};
use crate::src::objects::heap_object::{IsAccessorPair, IsJSFunction};
use crate::src::objects::instance_type::IsWasmObject_InstanceType;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::{IsBooleanMap, Map};
use crate::src::objects::module::{JSModuleNamespace, Module};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsCustomElementsReceiverInstanceType, IsSpecialReceiverInstanceType, Object};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsTdzHole;
use crate::src::objects::property_details::{
    DONT_ENUM, NONE, PropertyAttributes, PropertyDetails, Representation, property_cell_type, property_constness,
    property_kind, property_location,
};
use crate::src::objects::prototype_info::PrototypeInfo;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, SharedStringAccessGuardIfNeeded};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{Union_Smi_4234, internal_Union_e13b5};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::wasm::value_type::{CanonicalValueType, kWasmExternRef, kWasmI32};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmFunctionData, WasmInternalFunction};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

pub unsafe fn CanInlinePropertyAccess(map: MapRef, access_mode: AccessMode) -> bool {
    // We can inline property access to prototypes of all primitives, except
    // the special Oddball ones that have no wrapper counterparts (i.e. Null,
    // Undefined and TheHole).
    // We can only inline accesses to dictionary mode holders if the access is a
    // load and the holder is a prototype. The latter ensures a 1:1
    // relationship between the map and the object (and therefore the property
    // dictionary).
    const { assert!(instance_types::ODDBALL_TYPE as i32 == instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE as i32) };
    if IsBooleanMap(MapRef::object(&raw const map).internal_op_deref_const_a21ff()) {
        return true;
    }
    if MapRef::instance_type(&raw const map) < instance_types::LAST_PRIMITIVE_HEAP_OBJECT_TYPE {
        return true;
    }
    if MapRef::IsJSObjectMap(&raw const map) {
        if MapRef::is_dictionary_map(&raw const map) {
            return false;
        }
        // TODO(verwaest): Allowlist contexts to which we have access.
        return !MapRef::has_named_interceptor(&raw const map) && !MapRef::is_access_check_needed(&raw const map);
    }
    if MapRef::IsAnyWasmObjectMap(&raw const map) {
        // Accesses to Wasm objects all go through the prototype chain, but
        // we can't express that in this helper function.
        return true;
    }
    false
}

pub unsafe fn op_shl(os: *mut ostream, access_mode: AccessMode) -> *mut ostream {
    match access_mode {
        access_mode::kLoad => return op_shl_char_traits_i8_i8_ptr(os, c"Load".as_ptr()),
        access_mode::kStore => return op_shl_char_traits_i8_i8_ptr(os, c"Store".as_ptr()),
        access_mode::kStoreInLiteral => return op_shl_char_traits_i8_i8_ptr(os, c"StoreInLiteral".as_ptr()),
        access_mode::kHas => return op_shl_char_traits_i8_i8_ptr(os, c"Has".as_ptr()),
        access_mode::kDefine => return op_shl_char_traits_i8_i8_ptr(os, c"Define".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl ElementAccessInfo {
    pub unsafe fn ctor_ZoneVector_MapRef_ref(
        this: *mut Self,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
        elements_kind: ElementsKind,
        zone: *mut Zone,
    ) {
        (*this).elements_kind_ = elements_kind;
        (*this).string_keys_ = false;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            lookup_start_object_maps,
        );
        (*this).transition_sources_ = ZoneVector::<MapRef>::new(zone);
        (*this).accessor_ = OptionalRef::<ObjectRef>::new();
        (*this).target_ = OptionalRef::<ObjectRef>::new();
        rt::check!(
            !ZoneVector::<MapRef>::empty(lookup_start_object_maps),
            V8_Fatal,
            c"!lookup_start_object_maps.empty()"
        );
    }

    /// For Proxy-on-Prototype mode.
    pub unsafe fn ctor_MapRef(
        this: *mut Self,
        map: MapRef,
        accessor: ObjectRef,
        target: ObjectRef,
        string_keys: bool,
        zone: *mut Zone,
    ) {
        (*this).elements_kind_ = NO_ELEMENTS;
        (*this).string_keys_ = string_keys;
        (*this).lookup_start_object_maps_ = ZoneVector::<MapRef>::new_T_Zone_ptr(
            initializer_list::<MapRef> { __begin_: &[map] as *const [MapRef; 1] as *const MapRef, __size_: 1 },
            zone,
        );
        (*this).transition_sources_ = ZoneVector::<MapRef>::new(zone);
        (*this).accessor_ = OptionalRef::<ObjectRef>::new_ObjectRef(accessor);
        (*this).target_ = OptionalRef::<ObjectRef>::new_ObjectRef(target);
    }
}

impl PropertyAccessInfo {
    pub unsafe fn Invalid(ret: *mut Self, zone: *mut Zone) { Self::ctor(ret, zone); }

    pub unsafe fn NotFound(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef, holder: OptionalRef<JSObjectRef>) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_e5efb(
            ret,
            zone,
            Self::kNotFound,
            holder,
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn DataField(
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
        Self::ctor_Kind_OptionalJSObjectRef_OptionalMapRef_FieldIn(
            ret,
            Self::kDataField,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
            dependencies,
        );
    }

    pub unsafe fn FastDataConstant(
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
        Self::ctor_Kind_OptionalJSObjectRef_OptionalMapRef_FieldIn(
            ret,
            Self::kFastDataConstant,
            holder,
            transition_map,
            field_index,
            field_representation,
            field_type,
            field_owner_map,
            field_map,
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
            dependencies,
        );
    }

    pub unsafe fn FastAccessorConstant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        constant: OptionalRef<ObjectRef>,
        api_holder: OptionalRef<JSObjectRef>,
    ) {
        // name
        Self::ctor_Zone_ptr_Kind_OptionalJSObjectRef_OptionalObjec(
            ret,
            zone,
            Self::kFastAccessorConstant,
            holder,
            constant,
            api_holder,
            OptionalRef::<NameRef>::new(),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn ModuleExport(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        cell: CellRef,
        holder: OptionalRef<JSObjectRef>,
    ) {
        // constant
        // api_holder
        // name
        Self::ctor_Zone_ptr_Kind_OptionalJSObjectRef_OptionalObjec(
            ret,
            zone,
            Self::kModuleExport,
            holder,
            OptionalRef::<ObjectRef>::new_CellRef(cell),
            OptionalRef::<JSObjectRef>::new(),
            OptionalRef::<NameRef>::new(),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn StringLength(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_e5efb(
            ret,
            zone,
            Self::kStringLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn StringWrapperLength(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_e5efb(
            ret,
            zone,
            Self::kStringWrapperLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn TypedArrayLength(ret: *mut Self, zone: *mut Zone, receiver_map: MapRef) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_e5efb(
            ret,
            zone,
            Self::kTypedArrayLength,
            OptionalRef::<JSObjectRef>::new(),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
        Self::set_elements_kind(ret, MapRef::elements_kind(&raw const receiver_map));
    }

    pub unsafe fn DictionaryDataField(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_99eed(
            ret,
            zone,
            Self::kDictionaryDataField,
            holder,
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn DictionaryProtoDataConstant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: JSObjectRef,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        Self::compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_99eed(
            ret,
            zone,
            Self::kDictionaryProtoDataConstant,
            OptionalRef::<JSObjectRef>::new_JSObjectRef(holder),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
            dictionary_index,
            name,
        );
    }

    pub unsafe fn DictionaryProtoAccessorConstant(
        ret: *mut Self,
        zone: *mut Zone,
        receiver_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        constant: ObjectRef,
        api_holder: OptionalRef<JSObjectRef>,
        property_name: NameRef,
    ) {
        Self::ctor_Zone_ptr_Kind_OptionalJSObjectRef_OptionalObjec(
            ret,
            zone,
            Self::kDictionaryProtoAccessorConstant,
            holder,
            OptionalRef::<ObjectRef>::new_ObjectRef(constant),
            api_holder,
            OptionalRef::<NameRef>::new_NameRef(property_name),
            &mut ZoneVector::<MapRef>::new_T_Zone_ptr(
                initializer_list::<MapRef> {
                    __begin_: &[receiver_map] as *const [MapRef; 1] as *const MapRef,
                    __size_: 1,
                },
                zone,
            ),
        );
    }

    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).kind_ = Self::kInvalid;
        (*this).lookup_start_object_maps_ = ZoneVector::<MapRef>::new(zone);
        (*this).constant_ = OptionalRef::<ObjectRef>::new();
        (*this).holder_ = OptionalRef::<JSObjectRef>::new();
        (*this).api_holder_ = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies_ = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map_ = OptionalRef::<MapRef>::new();
        (*this).field_index_ = FieldIndex::new();
        (*this).field_representation_ = Representation::None_();
        (*this).field_type_ = Type::None_();
        (*this).field_owner_map_ = OptionalRef::<MapRef>::new();
        (*this).field_map_ = OptionalRef::<MapRef>::new();
        (*this).dictionary_index_ = InternalIndex::NotFound();
        (*this).name_ = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_e5efb(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfo_Kind,
        holder: OptionalRef<JSObjectRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
    ) {
        (*this).kind_ = kind;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            lookup_start_object_maps,
        );
        (*this).constant_ = OptionalRef::<ObjectRef>::new();
        (*this).holder_ = holder;
        (*this).api_holder_ = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies_ = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map_ = OptionalRef::<MapRef>::new();
        (*this).field_index_ = FieldIndex::new();
        (*this).field_representation_ = Representation::None_();
        (*this).field_type_ = Type::None_();
        (*this).field_owner_map_ = OptionalRef::<MapRef>::new();
        (*this).field_map_ = OptionalRef::<MapRef>::new();
        (*this).dictionary_index_ = InternalIndex::NotFound();
        (*this).name_ = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn ctor_Zone_ptr_Kind_OptionalJSObjectRef_OptionalObjec(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfo_Kind,
        holder: OptionalRef<JSObjectRef>,
        constant: OptionalRef<ObjectRef>,
        api_holder: OptionalRef<JSObjectRef>,
        name: OptionalRef<NameRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
    ) {
        (*this).kind_ = kind;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            lookup_start_object_maps,
        );
        (*this).constant_ = constant;
        (*this).holder_ = holder;
        (*this).api_holder_ = api_holder;
        (*this).unrecorded_dependencies_ = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map_ = OptionalRef::<MapRef>::new();
        (*this).field_index_ = FieldIndex::new();
        (*this).field_representation_ = Representation::None_();
        (*this).field_type_ = Type::Any();
        (*this).field_owner_map_ = OptionalRef::<MapRef>::new();
        (*this).field_map_ = OptionalRef::<MapRef>::new();
        (*this).dictionary_index_ = InternalIndex::NotFound();
        (*this).name_ = name;
    }

    pub unsafe fn ctor_Kind_OptionalJSObjectRef_OptionalMapRef_FieldIn(
        this: *mut Self,
        kind: PropertyAccessInfo_Kind,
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
        (*this).kind_ = kind;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            lookup_start_object_maps,
        );
        (*this).constant_ = OptionalRef::<ObjectRef>::new();
        (*this).holder_ = holder;
        (*this).api_holder_ = OptionalRef::<JSObjectRef>::new();
        ZoneVector::<*const CompilationDependency>::internal_ctor_T_526a1(
            &raw mut (*this).unrecorded_dependencies_,
            unrecorded_dependencies,
        );
        (*this).transition_map_ = transition_map;
        (*this).field_index_ = field_index;
        (*this).field_representation_ = field_representation;
        (*this).field_type_ = field_type;
        (*this).field_owner_map_ = OptionalRef::<MapRef>::new_MapRef(field_owner_map);
        (*this).field_map_ = field_map;
        (*this).dictionary_index_ = InternalIndex::NotFound();
        (*this).name_ = OptionalRef::<NameRef>::new();
    }

    pub unsafe fn compiler_ctor_Zone_ptr_Kind_OptionalJSObjectRef_ZoneVector_Ma_99eed(
        this: *mut Self,
        zone: *mut Zone,
        kind: PropertyAccessInfo_Kind,
        holder: OptionalRef<JSObjectRef>,
        lookup_start_object_maps: *mut ZoneVector<MapRef>,
        dictionary_index: InternalIndex,
        name: NameRef,
    ) {
        (*this).kind_ = kind;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            lookup_start_object_maps,
        );
        (*this).constant_ = OptionalRef::<ObjectRef>::new();
        (*this).holder_ = holder;
        (*this).api_holder_ = OptionalRef::<JSObjectRef>::new();
        (*this).unrecorded_dependencies_ = ZoneVector::<*const CompilationDependency>::new(zone);
        (*this).transition_map_ = OptionalRef::<MapRef>::new();
        (*this).field_index_ = FieldIndex::new();
        (*this).field_representation_ = Representation::None_();
        (*this).field_type_ = Type::Any();
        (*this).field_owner_map_ = OptionalRef::<MapRef>::new();
        (*this).field_map_ = OptionalRef::<MapRef>::new();
        (*this).dictionary_index_ = dictionary_index;
        (*this).name_ = OptionalRef::<NameRef>::new_NameRef(name);
    }
}

pub unsafe fn OptionalRefEquals_JSObjectRef(lhs: OptionalRef<JSObjectRef>, rhs: OptionalRef<JSObjectRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(
        OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(&mut lhs.compiler_op_arrow_const_649d4())
            as *const ObjectRef,
        rhs.compiler_value_const_7dc3a().base.base.base,
    )
}

pub unsafe fn OptionalRefEquals_MapRef(lhs: OptionalRef<MapRef>, rhs: OptionalRef<MapRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(
        OptionalRef_ArrowOperatorHelper::<MapRef>::op_arrow(&mut lhs.compiler_op_arrow_const_e229c())
            as *const ObjectRef,
        rhs.compiler_value_const_c8d05().base.base,
    )
}

pub unsafe fn OptionalRefEquals_ObjectRef(lhs: OptionalRef<ObjectRef>, rhs: OptionalRef<ObjectRef>) -> bool {
    if !lhs.has_value() {
        return !rhs.has_value();
    }
    if !rhs.has_value() {
        return false;
    }
    ObjectRef::equals(
        OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(&mut lhs.compiler_op_arrow_const_e4f7d()),
        rhs.compiler_value_const_89a8a(),
    )
}

pub unsafe fn AppendVector<T: Copy>(dst: *mut ZoneVector<T>, src: *const ZoneVector<T>) {
    ZoneVector::<T>::internal_insert_T_T_T_332_303ed(
        dst,
        ZoneVector::<T>::end(dst),
        ZoneVector::<T>::begin_const(src),
        ZoneVector::<T>::end_const(src),
    );
}

impl PropertyAccessInfo {
    pub unsafe fn Merge(this: *mut Self, that: *const Self, access_mode: AccessMode, zone: *mut Zone) -> bool {
        if (*this).kind_ != (*that).kind_ {
            return false;
        }
        if !OptionalRefEquals_JSObjectRef((*this).holder_, (*that).holder_) {
            return false;
        }
        match (*this).kind_ {
            Self::kInvalid => return true,
            Self::kDataField | Self::kFastDataConstant => {
                // Check if we actually access the same field (we use the
                // GetFieldAccessStubKey method here just like the ICs do
                // since that way we only compare the relevant bits of the
                // field indices).
                if (*this).field_index_.GetFieldAccessStubKey() != (*that).field_index_.GetFieldAccessStubKey() {
                    return false;
                }
                match access_mode {
                    access_mode::kHas | access_mode::kLoad => {
                        if !(*this).field_representation_.Equals((*that).field_representation_) {
                            if (*this).field_representation_.IsDouble() || (*that).field_representation_.IsDouble() {
                                return false;
                            }
                            (*this).field_representation_ = Representation::Tagged();
                        }
                        if !OptionalRefEquals_MapRef((*this).field_map_, (*that).field_map_) {
                            (*this).field_map_ = OptionalRef::<MapRef>::new();
                        }
                    }
                    access_mode::kStore | access_mode::kStoreInLiteral | access_mode::kDefine => {
                        // For stores, the field map and field representation information
                        // must match exactly, otherwise we cannot merge the stores. We
                        // also need to make sure that in case of transitioning stores,
                        // the transition targets match.
                        if !OptionalRefEquals_MapRef((*this).field_map_, (*that).field_map_)
                            || !(*this).field_representation_.Equals((*that).field_representation_)
                            || !OptionalRefEquals_MapRef((*this).transition_map_, (*that).transition_map_)
                        {
                            return false;
                        }
                    }
                    _ => {}
                }
                (*this).field_type_ = Type::Union((*this).field_type_, (*that).field_type_, zone);
                AppendVector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps_,
                    &raw const (*that).lookup_start_object_maps_,
                );
                AppendVector::<*const CompilationDependency>(
                    &raw mut (*this).unrecorded_dependencies_,
                    &raw const (*that).unrecorded_dependencies_,
                );
                return true;
            }
            Self::kDictionaryProtoAccessorConstant | Self::kFastAccessorConstant => {
                // Check if we actually access the same constant.
                if !OptionalRefEquals_ObjectRef((*this).constant_, (*that).constant_) {
                    return false;
                }
                AppendVector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps_,
                    &raw const (*that).lookup_start_object_maps_,
                );
                return true;
            }
            Self::kDictionaryProtoDataConstant => {
                if (*this).dictionary_index_.op_ne((*that).dictionary_index_) {
                    return false;
                }
                AppendVector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps_,
                    &raw const (*that).lookup_start_object_maps_,
                );
                return true;
            }
            Self::kDictionaryDataField => {
                if (*this).dictionary_index_.op_ne((*that).dictionary_index_) {
                    return false;
                }
                AppendVector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps_,
                    &raw const (*that).lookup_start_object_maps_,
                );
                return true;
            }
            Self::kNotFound | Self::kStringLength | Self::kStringWrapperLength => {
                AppendVector::<MapRef>(
                    &raw mut (*this).lookup_start_object_maps_,
                    &raw const (*that).lookup_start_object_maps_,
                );
                return true;
            }
            Self::kTypedArrayLength => {
                return op_eq(
                    (*ZoneVector::<MapRef>::op_index(&raw mut (*this).lookup_start_object_maps_, 0)).base.base,
                    (*ZoneVector::<MapRef>::op_index_const(&raw const (*that).lookup_start_object_maps_, 0)).base.base,
                );
            }
            Self::kModuleExport => return false,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetConstFieldInfo(this: *const Self) -> ConstFieldInfo {
        if Self::IsFastDataConstant(this) {
            ConstFieldInfo::new_MapRef((*this).field_owner_map_.compiler_op_deref_const_071cb())
        } else {
            ConstFieldInfo::None_()
        }
    }
}

impl AccessInfoFactory {
    pub unsafe fn ctor(this: *mut Self, broker: *mut JSHeapBroker, zone: *mut Zone) {
        (*this).broker_ = broker;
        (*this).type_cache_ = TypeCache::Get();
        (*this).zone_ = zone;
    }

    pub unsafe fn ObjectMayHaveElements(this: *const Self, obj: JSObjectRef, map: MapRef) -> bool {
        if IsCustomElementsReceiverInstanceType(MapRef::instance_type(&raw const map)) {
            return true;
        }
        // Ruled out by non-"custom elements" receiver type:
        if MapRef::is_extensible(&raw const map) {
            return true;
        }
        // When the map is not extensible (as we just checked), an empty elements
        // array will always remain empty.
        let elements = JSObjectRef::elements(&raw const obj, Self::broker(this), kRelaxedLoad);
        if !elements.has_value() {
            return true;
        }
        op_ne(
            elements.compiler_value_const_e780c().base.base,
            JSHeapBroker::empty_fixed_array(Self::broker(this)).base.base.base,
        ) && op_ne(
            elements.compiler_value_const_e780c().base.base,
            JSHeapBroker::empty_slow_element_dictionary(Self::broker(this)).base,
        )
    }

    pub unsafe fn ObjectMayHaveOwnProperties(this: *const Self, obj: JSObjectRef, map: MapRef) -> bool {
        if IsSpecialReceiverInstanceType(MapRef::instance_type(&raw const map)) {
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
                JSObjectRef::object(&raw const obj).internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver,
            );
            HashTableBase::NumberOfElements(dict.op_arrow() as *const HashTableBase) > 0
        } else {
            MapRef::NumberOfOwnDescriptors(&raw const map) > 0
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
    pub unsafe fn ObjectIsSuitableProxyTarget(
        this: *const Self,
        key_type: AccessInfoFactory_KeyType,
        obj: JSObjectRef,
    ) -> bool {
        let map = HeapObjectRef::map(&raw const obj.base.base, Self::broker(this));
        // If the object is empty and frozen, it is statically guaranteed to remain
        // that way, satisfying the fast path's requirements.
        if !Self::ObjectMayHaveElements(this, obj, map)
            && (key_type == access_info_factory_key_type::kIndex || !Self::ObjectMayHaveOwnProperties(this, obj, map))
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
        if !IsCustomElementsReceiverInstanceType(MapRef::instance_type(&raw const map))
            && MapRef::is_stable(&raw const map)
            && MapRef::NumberOfOwnDescriptors(&raw const map) == 0
            && IsFastElementsKind(MapRef::elements_kind(&raw const map))
        {
            CompilationDependencies::DependOnStableMap(Self::dependencies(this), map);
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

    pub unsafe fn ComputeElementAccessInfo(
        ret: *mut __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>,
        this: *const Self,
        map: MapRef,
        access_mode: AccessMode,
    ) {
        if MapRef::CanInlineElementAccess(&raw const map) {
            {
                rt::local!(t_1, ElementAccessInfo);
                let t_2: [MapRef; 1] = [map];
                let mut t_3 = ZoneVector::<MapRef>::new_T_Zone_ptr(
                    initializer_list::<MapRef> { __begin_: &raw const t_2 as *const MapRef, __size_: 1 },
                    Self::zone(this),
                );
                ElementAccessInfo::ctor_ZoneVector_MapRef_ref(
                    t_1,
                    &raw mut t_3,
                    MapRef::elements_kind(&raw const map),
                    Self::zone(this),
                );
                __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::ctor_ElementAccessInfo_0(ret, t_1);
            }
            return;
        }
        if MapRef::IsAnyWasmObjectMap(&raw const map)
            && (access_mode == access_mode::kLoad || access_mode == access_mode::kStore)
        {
            // See if there is a Proxy on the prototype chain that will handle
            // element accesses.
            let mut prototype = MapRef::prototype(&raw const map, Self::broker(this));
            let mut prototypes_may_have_properties = false;
            loop {
                if ObjectRef::IsNull(&raw const prototype.base) {
                    *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                    return;
                }
                let proto_map = HeapObjectRef::map(&raw const prototype, Self::broker(this));
                if MapRef::is_access_check_needed(&raw const proto_map) {
                    *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                    return;
                }
                if MapRef::IsJSObjectMap(&raw const proto_map) {
                    // Any regular prototypes on the chain must be guaranteed not to have
                    // or later acquire any elements. We need to require this for both
                    // indexed and named mode.
                    if Self::ObjectMayHaveElements(this, ObjectRef::AsJSObject(&raw const prototype.base), proto_map) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    // If the Proxy trap we'll find later (see reads of
                    // {prototypes_may_have_properties}) supports named properties, we'll
                    // need to know whether prototypes contained any named properties.
                    prototypes_may_have_properties = prototypes_may_have_properties
                        || Self::ObjectMayHaveOwnProperties(
                            this,
                            ObjectRef::AsJSObject(&raw const prototype.base),
                            proto_map,
                        );
                    // This prototype is okay. Continue walking the chain.
                    prototype = MapRef::prototype(&raw const proto_map, Self::broker(this));
                    continue;
                }
                if MapRef::IsJSProxyMap(&raw const proto_map) {
                    let proxy = ObjectRef::AsJSProxy(&raw const prototype.base);
                    if JSProxyRef::is_revocable(&raw const proxy) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    // Check the "handler". We do this first because the specific trap
                    // function we find determines what to require from the "target".
                    let maybe_handler = JSProxyRef::GetHandler(&raw const proxy, Self::broker(this));
                    if !maybe_handler.has_value() {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    if !ObjectRef::IsJSObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut maybe_handler.compiler_op_arrow_const_e4f7d(),
                    )) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let handler = ObjectRef::AsJSObject(&maybe_handler.compiler_value_const_89a8a());
                    let handler_map = HeapObjectRef::map(&raw const handler.base.base, Self::broker(this));
                    // We could implement support for dictionary-mode or unstable handlers,
                    // but it's probably not worth it.
                    if MapRef::is_dictionary_map(&raw const handler_map) || !MapRef::is_stable(&raw const handler_map) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let trap_name = (if access_mode == access_mode::kLoad {
                        JSHeapBroker::get_string(Self::broker(this))
                    } else {
                        JSHeapBroker::set_string(Self::broker(this))
                    })
                    .base
                    .base;
                    rt::local!(trap_info, PropertyAccessInfo);
                    JSHeapBroker::GetPropertyAccessInfo(
                        trap_info,
                        Self::broker(this),
                        handler_map,
                        trap_name,
                        access_mode::kLoad,
                        OptionalRef::<ObjectRef>::new(),
                    );
                    if !PropertyAccessInfo::IsFastDataConstant(trap_info) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let repr = PropertyAccessInfo::field_representation(trap_info);
                    if !repr.IsHeapObject() && !repr.IsTagged() {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let trap_holder = PropertyAccessInfo::holder(trap_info);
                    let trap_holder_ref: JSObjectRef =
                        if trap_holder.has_value() { trap_holder.compiler_value_const_7dc3a() } else { handler };
                    let trap = JSObjectRef::GetOwnFastConstantDataProperty(
                        &raw const trap_holder_ref,
                        Self::broker(this),
                        repr,
                        PropertyAccessInfo::field_index(trap_info),
                        Self::dependencies(this),
                    );
                    if !trap.has_value() {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let trap_value = trap.compiler_value_const_89a8a();
                    // Check that the trap is a Wasm function. We require that for spec
                    // compliance reasons: the JS-to-Wasm value conversion of parameters
                    // hides the fact that we're not emitting toString conversion operations
                    // for the property keys, which is in particular helpful when the
                    // Wasm function wants integer indices anyway.
                    if !ObjectRef::IsHeapObject(&raw const trap_value) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    // Support for other callables is not implemented.
                    if !ObjectRef::IsJSFunction(&ObjectRef::AsHeapObject(&raw const trap_value).base) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let sfi =
                        JSFunctionRef::shared(&ObjectRef::AsJSFunction(&raw const trap_value), Self::broker(this));
                    let trusted_data = SharedFunctionInfo::GetTrustedData(
                        SharedFunctionInfoRef::object(&raw const sfi).internal_op_arrow_const_e867b().op_arrow(),
                        IsolateForSandbox::new_LocalIsolate(JSHeapBroker::local_isolate_or_isolate(Self::broker(this))),
                    );
                    let mut wasm_data = <internal_Tagged_c3d49<WasmExportedFunctionData>>::new();
                    if !TryCast_d8c6(trusted_data, &raw mut wasm_data) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let wasm_signature = WasmInternalFunction::sig(
                        WasmFunctionData::internal(wasm_data.op_arrow() as *const WasmFunctionData).op_arrow(),
                    );
                    if Signature::<CanonicalValueType>::parameter_count(
                        wasm_signature as *const Signature<CanonicalValueType>,
                    ) < 2
                    {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let key_type = Signature::<CanonicalValueType>::GetParam(
                        wasm_signature as *const Signature<CanonicalValueType>,
                        1,
                    );
                    // Check the "target".
                    let maybe_target = JSProxyRef::GetTarget(&raw const proxy, Self::broker(this));
                    if !maybe_target.has_value() {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    if !ObjectRef::IsJSObject(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
                        &mut maybe_target.compiler_op_arrow_const_e4f7d(),
                    )) {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    let target = ObjectRef::AsJSObject(&maybe_target.compiler_value_const_89a8a());
                    if kWasmExternRef.base.op_eq_CanonicalValueType(key_type) {
                        // If the prototypes would handle some keys, we cannot take the fast
                        // path, because it would let the trap handle all keys.
                        if prototypes_may_have_properties {
                            *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                            return;
                        }
                        if !Self::ObjectIsSuitableProxyTarget(this, access_info_factory_key_type::kString, target) {
                            *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                            return;
                        }
                    } else if kWasmI32.op_eq_CanonicalValueType(key_type) {
                        if !Self::ObjectIsSuitableProxyTarget(this, access_info_factory_key_type::kIndex, target) {
                            *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                            return;
                        }
                    } else {
                        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                        return;
                    }
                    // Finally: all good!
                    PropertyAccessInfo::RecordDependencies(trap_info, Self::dependencies(this));
                    if trap_holder.has_value() {
                        CompilationDependencies::DependOnStablePrototypeChains(
                            Self::dependencies(this),
                            PropertyAccessInfo::lookup_start_object_maps(trap_info),
                            kStartAtReceiver,
                            OptionalRef::<JSObjectRef>::new_JSObjectRef(trap_holder.compiler_value_const_7dc3a()),
                        );
                    } else {
                        CompilationDependencies::DependOnStableMap(Self::dependencies(this), handler_map);
                    }
                    let string_keys = kWasmExternRef.base.op_eq_CanonicalValueType(key_type);
                    {
                        rt::local!(t_4, ElementAccessInfo);
                        ElementAccessInfo::ctor_MapRef(
                            t_4,
                            map,
                            trap_value,
                            target.base.base.base,
                            string_keys,
                            Self::zone(this),
                        );
                        __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::ctor_ElementAccessInfo_0(ret, t_4);
                    }
                    return;
                }
                if MapRef::IsAnyWasmObjectMap(&raw const proto_map) {
                    // Wasm objects are opaque and frozen, so we can safely skip over them.
                    prototype = MapRef::prototype(&raw const proto_map, Self::broker(this));
                    continue;
                }
                // Nothing else can occur on prototype chains.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
    }

    pub unsafe fn ComputeElementAccessInfos(
        this: *const Self,
        feedback: *const ElementAccessFeedback,
        access_infos: *mut ZoneVector<ElementAccessInfo>,
    ) -> bool {
        let access_mode = KeyedAccessMode::access_mode(&ElementAccessFeedback::keyed_mode(feedback));
        if access_mode == access_mode::kLoad || access_mode == access_mode::kHas {
            // For polymorphic loads of similar elements kinds (i.e. all tagged or all
            // double), always use the "worst case" code without a transition.  This is
            // much faster than transitioning the elements to the worst case, trading a
            // TransitionElementsKind for a CheckMaps, avoiding mutation of the array.
            rt::local!(access_info, __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>);
            Self::ConsolidateElementLoad(access_info, this, feedback);
            let _access_info = rt::guard(access_info);
            if __optional_storage_base_ElementAccessInfo::__Cr_has_value_const_c7ad7(
                access_info as *const __optional_storage_base_ElementAccessInfo,
            ) {
                ZoneVector::<ElementAccessInfo>::push_back_ElementAccessInfo_ref(access_infos, __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_op_deref_3969b(access_info));
                return true;
            }
        }
        let range_1 = ElementAccessFeedback::transition_groups(feedback);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range_1),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range_1),
        ) {
            let target = OptionalRef::<MapRef>::new_MapRef(*ZoneVector::<MapRef>::front_const(group));
            rt::local!(access_info, __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>);
            Self::ComputeElementAccessInfo(access_info, this, target.compiler_value_const_c8d05(), access_mode);
            let _access_info_2 = rt::guard(access_info);
            if !__optional_storage_base_ElementAccessInfo::__Cr_has_value_const_c7ad7(
                access_info as *const __optional_storage_base_ElementAccessInfo,
            ) {
                return false;
            }
            let mut i: usize = 1;
            while i < ZoneVector::<MapRef>::size(group) {
                'next: {
                    let map_ref = OptionalRef::<MapRef>::new_MapRef(*ZoneVector::<MapRef>::op_index_const(group, i));
                    if !map_ref.has_value() {
                        break 'next;
                    }
                    ElementAccessInfo::AddTransitionSource(__Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_op_arrow_f3827(access_info), map_ref.compiler_value_const_c8d05());
                }
                i = i.wrapping_add(1);
            }
            ZoneVector::<ElementAccessInfo>::push_back_ElementAccessInfo_ref(
                access_infos,
                __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_op_deref_3969b(
                    access_info,
                ),
            );
        }
        true
    }

    pub unsafe fn ComputeDataFieldAccessInfo(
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
        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(DescriptorArrayRef::object(
            &MapRef::instance_descriptors(&raw const map, Self::broker(this)),
        ));
        let details =
            DescriptorArray::GetDetails(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), descriptor);
        let details_representation = details.representation();
        if details_representation.IsNone() {
            // The ICs collect feedback in PREMONOMORPHIC state already,
            // but at this point the {receiver_map} might still contain
            // fields for which the representation has not yet been
            // determined by the runtime. So we need to catch this case
            // here and fall back to use the regular IC logic instead.
            Self::Invalid(ret, this);
            return;
        }
        let field_index =
            FieldIndex::ForDetails(MapRef::object(&raw const map).internal_op_deref_const_a21ff(), details);
        // Private brands are used when loading private methods, which are stored in a
        // BlockContext, an internal object.
        let mut field_type: Type =
            if Name::IsPrivateBrand(NameRef::object(&raw const name).internal_op_arrow_const_e867b().op_arrow()) {
                Type::OtherInternal()
            } else {
                Type::NonInternal()
            };
        let mut field_map = OptionalRef::<MapRef>::new();
        let mut unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(Self::zone(this));
        let descriptors_field_type = JSHeapBroker::CanonicalPersistentHandle_FieldType(
            Self::broker(this),
            DescriptorArray::GetFieldType(
                descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                descriptor,
            ),
        );
        let descriptors_field_type_ref = TryMakeRef_Object(
            Self::broker(this),
            Handle::<Object>::new_T_172::<FieldType>(descriptors_field_type),
            <Flags<u32>>::base_new_fa6b1(),
        );
        if !descriptors_field_type_ref.has_value() {
            Self::Invalid(ret, this);
            return;
        }
        // Note: FindFieldOwner may be called multiple times throughout one
        // compilation. This is safe since its result is fixed for a given map and
        // descriptor.
        let field_owner_map = MapRef::FindFieldOwner(&raw const map, Self::broker(this), descriptor);
        if details_representation.IsSmi() {
            field_type = Type::SignedSmall();
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
        } else if details_representation.IsDouble() {
            field_type = (*(*this).type_cache_).kFloat64;
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
        } else if details_representation.IsHeapObject() {
            if IsNone(descriptors_field_type.internal_op_deref_const_2c754()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::kFieldTypesCanBeClearedOnGC) };
                match access_mode {
                    access_mode::kStore | access_mode::kStoreInLiteral | access_mode::kDefine => {
                        Self::Invalid(ret, this);
                        return;
                    }
                    access_mode::kLoad | access_mode::kHas => {}
                    _ => {}
                }
            }
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    map,
                    field_owner_map,
                    descriptor,
                    details_representation,
                ),
            );
            if IsClass(descriptors_field_type.internal_op_deref_const_2c754()) {
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = TryMakeRef_Map_Tagged_Map(
                    Self::broker(this),
                    FieldType::AsClass(descriptors_field_type.internal_op_deref_const_2c754()),
                    <Flags<u32>>::base_new_fa6b1(),
                );
                if !maybe_field_map.has_value() {
                    Self::Invalid(ret, this);
                    return;
                }
                field_map = maybe_field_map;
                // field_type can only be inferred from field_map if it is stable and we
                // add a stability dependency. This happens on use in the access builder.
            }
        } else {
            rt::check!(details_representation.IsTagged(), V8_Fatal, c"details_representation.IsTagged()");
        }
        // TODO(turbofan): We may want to do this only depending on the use
        // of the access info.
        ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
            &raw mut unrecorded_dependencies,
            &mut CompilationDependencies::FieldTypeDependencyOffTheRecord(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
                descriptors_field_type_ref.compiler_value_const_89a8a(),
            ),
        );
        let constness = MapRef::GetPropertyDetails(&raw const map, (*this).broker_, descriptor).constness();
        if constness == property_constness::kConst {
            let mut constness_dep = CompilationDependencies::FieldConstnessDependencyOffTheRecord(
                Self::dependencies(this),
                map,
                field_owner_map,
                descriptor,
            );
            if constness_dep.__Cr_to_bool_const_b2e93() {
                ZoneVector::<*const CompilationDependency>::internal_push_back_T_8c5cf(
                    &raw mut unrecorded_dependencies,
                    __Cr_optional_15d95::<*const CompilationDependency>::__Cr_op_deref_67575(&raw mut constness_dep),
                );
                PropertyAccessInfo::FastDataConstant(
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
            if access_mode != access_mode::kLoad && access_mode != access_mode::kHas {
                PropertyAccessInfo::Invalid(ret, Self::zone(this));
                return;
            }
        }
        PropertyAccessInfo::DataField(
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

pub unsafe fn AccessorAccessInfoHelper(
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
    get_accessors: *mut __Cr_function_7c2b3<Handle<Object>>,
) {
    let holder_instance_type = MapRef::instance_type(&raw const holder_map);
    if holder_instance_type == instance_types::JS_MODULE_NAMESPACE_TYPE
        || holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
    {
        let proto_info = DirectHandle::<PrototypeInfo>::internal_new_T_674_f08ef(
            JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<PrototypeInfo>(
                broker,
                internal_Cast_T_SourceLocation_520_7b03b::<Union_Smi_4234, PrototypeInfo>(
                    Map::prototype_info(
                        MapRef::object(&raw const holder_map).internal_op_arrow_const_e867b().op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        let module_namespace = DirectHandle::<JSModuleNamespace>::internal_new_T_674_f08ef(
            JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<JSModuleNamespace>(
                broker,
                internal_Cast_T_SourceLocation_520_31341::<
                    internal_Union_e13b5<JSModuleNamespace, Undefined>,
                    JSModuleNamespace,
                >(
                    PrototypeInfo::module_namespace(proto_info.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
            ),
        );
        // A deferred module namespace triggers synchronous evaluation of its
        // module on the first non-symbol property access. We can only fold the
        // access into a direct cell load once that module is already evaluated;
        // before then, the load must go through the slow path that triggers
        // evaluation. The evaluated state is monotonic (a module never leaves
        // kEvaluated), so this remains valid for the lifetime of the optimized
        // code without an extra compilation dependency.
        if holder_instance_type == instance_types::JS_DEFERRED_MODULE_NAMESPACE_TYPE
            && Module::status(
                JSModuleNamespace::module(module_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ) != Module::kEvaluated
        {
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        let cell = JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<Cell>(broker, internal_Cast_Tagged_Object_SourceLocation_520_19179::<Cell>(ObjectHashTableBase::<ObjectHashTable, ObjectHashTableShape>::internal_Lookup_DirectHandle_Object_i32_23a6e(Module::exports(JSModuleNamespace::module(module_namespace.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()).op_arrow() as *mut ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>, DirectHandle::<Object>::internal_new_T_674_84c5b::<Name>(NameRef::object(&raw const name)), Smi::ToInt(Object::GetHash(Tagged_Object::new_TaggedImpl_1_usize(NameRef::object(&raw const name).internal_op_deref_const_a21ff().base.base)))), SourceLocation::CurrentIfDebug()));
        if IsAnyStore(access_mode) {
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-set-p-v-receiver
            // https://tc39.es/ecma262/#sec-module-namespace-exotic-objects-defineownproperty-p-desc
            //
            // Storing to a module namespace object is always an error or a no-op in
            // JS.
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        if IsTdzHole(Cell::value_RelaxedLoadTag(cell.internal_op_arrow_const_e867b().op_arrow(), kRelaxedLoad)) {
            // This module has not been fully initialized yet.
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        let cell_ref = TryMakeRef_Cell(broker, cell, <Flags<u32>>::base_new_fa6b1());
        if !cell_ref.has_value() {
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        PropertyAccessInfo::ModuleExport(ret, zone, receiver_map, cell_ref.compiler_value_const_2d9ee(), holder);
        return;
    }
    if access_mode == access_mode::kHas {
        // kHas is not supported for dictionary mode objects.
        // HasProperty checks don't call getter/setters, existence is sufficient.
        PropertyAccessInfo::FastAccessorConstant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalRef::<ObjectRef>::new(),
            OptionalRef::<JSObjectRef>::new(),
        );
        return;
    }
    let maybe_accessors =
        DirectHandle::<Object>::internal_new_T_674_f08ef(__Cr_function_7c2b3::<Handle<Object>>::call(get_accessors));
    if !IsAccessorPair(maybe_accessors.internal_op_deref_const_1a7e3()) {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    let accessors = internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorPair>(
        maybe_accessors,
        SourceLocation::CurrentIfDebug(),
    );
    let accessor = JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
        broker,
        if access_mode == access_mode::kLoad {
            AccessorPair::getter_AcquireLoadTag(
                accessors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            )
        } else {
            AccessorPair::setter_AcquireLoadTag(
                accessors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            )
        },
    );
    let accessor_ref = TryMakeRef_Object(broker, accessor, <Flags<u32>>::base_new_fa6b1());
    if !accessor_ref.has_value() {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    let mut api_holder_ref = OptionalRef::<JSObjectRef>::new();
    if !IsJSFunction(accessor.internal_op_deref_const_2e33d()) {
        rt::local!(optimization, CallOptimization);
        CallOptimization::ctor_LocalIsolate(optimization, JSHeapBroker::local_isolate_or_isolate(broker), accessor);
        if !CallOptimization::is_simple_api_call(optimization)
            || CallOptimization::IsCrossContextLazyAccessorPair(
                optimization,
                NativeContextRef::object(&JSHeapBroker::target_native_context(broker)).internal_op_deref_const_a21ff(),
                MapRef::object(&raw const holder_map).internal_op_deref_const_a21ff(),
            )
        {
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        let mut holder_lookup: CallOptimization_HolderLookup = 0;
        let api_holder = JSHeapBroker::CanonicalPersistentHandle_325::<JSObject>(
            broker,
            CallOptimization::LookupHolderOfExpectedType_LocalIsolate(
                optimization,
                JSHeapBroker::local_isolate_or_isolate(broker),
                DirectHandle::<Map>::internal_new_T_674_f08ef(MapRef::object(&raw const receiver_map)),
                &raw mut holder_lookup,
            ),
        );
        if holder_lookup == CallOptimization::kHolderNotFound {
            PropertyAccessInfo::Invalid(ret, zone);
            return;
        }
        if !api_holder.base.is_null() {
            api_holder_ref = TryMakeRef_JSObject(broker, api_holder, <Flags<u32>>::base_new_fa6b1());
            if !api_holder_ref.has_value() {
                PropertyAccessInfo::Invalid(ret, zone);
                return;
            }
        }
    }
    if access_mode == access_mode::kLoad {
        let mut cached_property_name =
            FunctionTemplateInfo::TryGetCachedPropertyName(isolate, accessor.internal_op_deref_const_2e33d());
        if cached_property_name.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let cached_property_name_ref = TryMakeRef_Name_Tagged_Name(
                broker,
                *__Cr_optional_15d95::<internal_Tagged_c3d49<Name>>::__Cr_value_f7c19(&raw mut cached_property_name),
                <Flags<u32>>::base_new_fa6b1(),
            );
            if cached_property_name_ref.has_value() {
                AccessInfoFactory::ComputePropertyAccessInfo(
                    ret,
                    ai_factory,
                    holder_map,
                    cached_property_name_ref.compiler_value_const_191ad(),
                    access_mode,
                    OptionalRef::<ObjectRef>::new_nullopt_t(nullopt),
                );
                if !PropertyAccessInfo::IsInvalid(ret) {
                    return;
                }
            }
        }
    }
    if MapRef::is_dictionary_map(&raw const holder_map) {
        rt::check!(!api_holder_ref.has_value(), V8_Fatal, c"!api_holder_ref.has_value()");
        PropertyAccessInfo::DictionaryProtoAccessorConstant(
            ret,
            zone,
            receiver_map,
            holder,
            accessor_ref.compiler_value_const_89a8a(),
            api_holder_ref,
            name,
        );
    } else {
        PropertyAccessInfo::FastAccessorConstant(
            ret,
            zone,
            receiver_map,
            holder,
            OptionalRef::<ObjectRef>::new_ObjectRef(accessor_ref.compiler_value_const_89a8a()),
            api_holder_ref,
        );
    }
}

impl AccessInfoFactory {
    pub unsafe fn ComputeAccessorDescriptorAccessInfo(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        holder_map: MapRef,
        holder: OptionalRef<JSObjectRef>,
        mut descriptor: InternalIndex,
        access_mode: AccessMode,
    ) {
        let mut descriptors = JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<DescriptorArray>(
            Self::broker(this),
            Map::instance_descriptors_AcquireLoadTag(
                MapRef::object(&raw const holder_map).internal_op_arrow_const_e867b().op_arrow(),
                kAcquireLoad,
            ),
        );
        let get_accessors = AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda {
            this_: this,
            descriptors: &raw mut descriptors,
            descriptor: &raw mut descriptor,
        };
        {
            rt::temp!(t_1, __Cr_function_7c2b3<Handle<Object>>);
            AccessorAccessInfoHelper(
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
                    __Cr_function_7c2b3::<Handle<Object>>::__Cr_ctor_Lambda_void_Lambda_647_1cafc(
                        t_1.p(),
                        get_accessors,
                    );
                    t_1.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda {
    pub this_: *const AccessInfoFactory,
    pub descriptors: *mut Handle<DescriptorArray>,
    pub descriptor: *mut InternalIndex,
}

impl AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> Handle<Object> {
        JSHeapBroker::CanonicalPersistentHandle_Object_Tagged_Object(
            AccessInfoFactory::broker((*this).this_),
            DescriptorArray::GetStrongValue(
                (*(*this).descriptors).internal_op_arrow_const_e867b().op_arrow(),
                *(*this).descriptor,
            ),
        )
    }
}

impl AccessInfoFactory {
    pub unsafe fn ComputeDictionaryProtoAccessInfo(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        receiver_map: MapRef,
        name: NameRef,
        holder: JSObjectRef,
        dictionary_index: InternalIndex,
        access_mode: AccessMode,
        details: PropertyDetails,
    ) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"V8_DICT_PROPERTY_CONST_TRACKING_BOOL".as_ptr()))
    }

    pub unsafe fn TryLoadPropertyDetails(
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
            let holder = DirectHandle::<JSObject>::internal_new_T_674_f08ef(JSObjectRef::object(
                OptionalRef_ArrowOperatorHelper::<JSObjectRef>::op_arrow(
                    &mut maybe_holder.compiler_op_arrow_const_649d4(),
                ),
            ));
            let dict = JSReceiver::property_dictionary(
                holder.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSReceiver
            );
            *index_out = HashTable::<NameDictionary, NameDictionaryShape>::FindEntry_DirectHandle_Name::<
                { NameDictionaryShape::kMatchNeedsHoleCheck },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(
                dict.op_arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                Self::isolate(this),
                DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
            );
            if (*index_out).is_found() {
                *details_out =
                    Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
                        DirectHandle<Name>,
                        { NameDictionary::kEntryDetailsIndex },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
                        { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
                    >(
                        dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>, *index_out
                    );
            }
        } else if IsWasmObject_InstanceType(MapRef::instance_type(&raw const map)) {
            // Skip to prototypes.
            return true;
        } else {
            let descriptors =
                DescriptorArrayRef::object(&MapRef::instance_descriptors(&raw const map, Self::broker(this)))
                    .internal_op_deref_const_a21ff();
            *index_out = DescriptorArray::Search_Tagged_Map(
                descriptors.op_arrow(),
                NameRef::object(&raw const name).internal_op_deref_const_a21ff(),
                MapRef::object(&raw const map).internal_op_deref_const_a21ff(),
                true,
            );
            if (*index_out).is_found() {
                *details_out = DescriptorArray::GetDetails(descriptors.op_arrow(), *index_out);
            }
        }
        true
    }
}

pub unsafe fn TryComputeDictionaryDataFieldAccessInfo(
    ret: *mut PropertyAccessInfo,
    zone: *mut Zone,
    map: MapRef,
    name: NameRef,
    handler: OptionalRef<ObjectRef>,
) {
    if !handler.has_value()
        || !ObjectRef::IsSmi(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut handler.compiler_op_arrow_const_e4f7d(),
        ))
    {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    // Receiver map must be a standard JSObject without access checks or
    // interceptors.
    if !MapRef::is_dictionary_map(&raw const map)
        || !MapRef::IsJSObjectMap(&raw const map)
        || MapRef::IsJSGlobalObjectMap(&raw const map)
        || MapRef::is_access_check_needed(&raw const map)
        || MapRef::has_named_interceptor(&raw const map)
    {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    let smi_handler = Cast_Smi_Object_Tagged(
        ObjectRef::object(OptionalRef_ArrowOperatorHelper::<ObjectRef>::op_arrow(
            &mut handler.compiler_op_arrow_const_e4f7d(),
        ))
        .internal_op_deref_const_2e33d(),
        SourceLocation::CurrentIfDebug(),
    );
    let smi_value = smi_handler.value();
    if LoadHandler::GetHandlerKind(smi_handler) != load_handler_kind::kNormal
        || !BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>(smi_value as u32)
    {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    let index = BitField_u32_7_23::base_decode_u32_f0a0f::<
        { BitField_u32_7_23::base_kMask_b6bd9 },
        { base_kShift_0b8df },
    >(smi_value as u32);
    if index == BitField_u32_7_23::base_kMax_377b5 {
        PropertyAccessInfo::Invalid(ret, zone);
        return;
    }
    PropertyAccessInfo::DictionaryDataField(
        ret,
        zone,
        map,
        OptionalRef::<JSObjectRef>::new(),
        InternalIndex::new(index as usize),
        name,
    );
}

impl AccessInfoFactory {
    pub unsafe fn ComputePropertyAccessInfo(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        mut map: MapRef,
        name: NameRef,
        access_mode: AccessMode,
        handler: OptionalRef<ObjectRef>,
    ) {
        rt::check!(NameRef::IsUniqueName(&raw const name), V8_Fatal, c"name.IsUniqueName()");
        // Dictionary property const tracking is unsupported with concurrent inlining.
        rt::local!(mumd_scope, JSHeapBroker_MapUpdaterGuardIfNeeded);
        JSHeapBroker_MapUpdaterGuardIfNeeded::ctor(mumd_scope, Self::broker(this));
        let _mumd_scope = rt::guard(mumd_scope);
        if access_mode == access_mode::kLoad {
            TryComputeDictionaryDataFieldAccessInfo(ret, Self::zone(this), map, name, handler);
            if !PropertyAccessInfo::IsInvalid(ret) {
                return;
            }
        }
        if access_mode == access_mode::kHas && !MapRef::IsJSReceiverMap(&raw const map) {
            Self::Invalid(ret, this);
            return;
        }
        // Check if it is safe to inline property access for the {map}.
        if !CanInlinePropertyAccess(map, access_mode) {
            Self::Invalid(ret, this);
            return;
        }
        // We support fast inline cases for certain JSObject getters.
        if access_mode == access_mode::kLoad || access_mode == access_mode::kHas {
            Self::LookupSpecialFieldAccessor(ret, this, map, name);
            if !PropertyAccessInfo::IsInvalid(ret) {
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
        // CompilationDependencies::DependOnStablePrototypeChains.
        if MapRef::IsPrimitiveMap(&raw const receiver_map) {
            let constructor = NativeContextRef::GetConstructorFunction(
                &JSHeapBroker::target_native_context(Self::broker(this)),
                Self::broker(this),
                receiver_map,
            );
            if !constructor.has_value() {
                Self::Invalid(ret, this);
                return;
            }
            map = JSFunctionRef::initial_map(
                OptionalRef_ArrowOperatorHelper::<JSFunctionRef>::op_arrow(
                    &mut constructor.compiler_op_arrow_const_4d239(),
                ),
                Self::broker(this),
            );
        }
        loop {
            let mut details = PropertyDetails::Empty(property_cell_type::kNoCell);
            let mut index = InternalIndex::NotFound();
            if !Self::TryLoadPropertyDetails(this, map, holder, name, &raw mut index, &raw mut details) {
                Self::Invalid(ret, this);
                return;
            }
            if index.is_found() {
                if IsAnyStore(access_mode) {
                    // Don't bother optimizing stores to read-only properties.
                    if details.IsReadOnly() {
                        Self::Invalid(ret, this);
                        return;
                    }
                    if details.kind() == property_kind::kData && holder.has_value() {
                        // This is a store to a property not found on the receiver but on a
                        // prototype. According to ES6 section 9.1.9 [[Set]], we need to
                        // create a new data property on the receiver. We can still optimize
                        // if such a transition already exists.
                        Self::LookupTransition(ret, this, receiver_map, name, holder, NONE);
                        return;
                    }
                }
                if IsDefiningStore(access_mode) {
                    if details.attributes() != NONE || details.kind() != property_kind::kData {
                        // We should store the property with WEC attributes, but that's not
                        // the attributes of the property that we found. We just bail out and
                        // let the runtime figure out what to do (which probably requires
                        // changing the object's map).
                        // Same for accessor case - we must reconfigure property to a data
                        // property.
                        Self::Invalid(ret, this);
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
                        Self::Invalid(ret, this);
                        return;
                    }
                    // TryLoadPropertyDetails only succeeds if we know the holder.
                    Self::ComputeDictionaryProtoAccessInfo(
                        ret,
                        this,
                        receiver_map,
                        name,
                        holder.compiler_value_const_7dc3a(),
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
                    Self::Invalid(ret, this);
                    return;
                }
                if access_mode == access_mode::kLoad && holder.has_value() {
                    Self::LookupSpecialFieldAccessorInHolder(
                        ret,
                        this,
                        receiver_map,
                        name,
                        holder.compiler_op_deref_const_42eec(),
                        details,
                        index,
                    );
                    if !PropertyAccessInfo::IsInvalid(ret) {
                        return;
                    }
                }
                if details.location() == property_location::kField {
                    if details.kind() == property_kind::kData {
                        Self::ComputeDataFieldAccessInfo(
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
                        Self::Invalid(ret, this);
                        return;
                    }
                } else {
                    Self::ComputeAccessorDescriptorAccessInfo(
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
            if MapRef::IsJSTypedArrayMap(&raw const map) && ObjectRef::IsString(&raw const name.base.base) {
                let name_str = ObjectRef::AsString(&raw const name.base.base);
                rt::local!(access_guard, SharedStringAccessGuardIfNeeded);
                SharedStringAccessGuardIfNeeded::ctor_Tagged_String__LocalIsolate_ptr(
                    access_guard,
                    StringRef::object(&raw const name_str).internal_op_deref_const_a21ff(),
                    JSHeapBroker::local_isolate_or_isolate(Self::broker(this)),
                );
                let _access_guard = rt::guard(access_guard);
                if IsSpecialIndex_SharedStringAccessGuardIfNeeded_ref(
                    StringRef::object(&raw const name_str).internal_op_deref_const_a21ff(),
                    access_guard,
                ) {
                    Self::Invalid(ret, this);
                    return;
                }
            }
            // Don't search on the prototype when storing in literals, or performing a
            // Define operation
            if access_mode == access_mode::kStoreInLiteral || access_mode == access_mode::kDefine {
                let mut attrs = NONE;
                if Name::IsAnyPrivate(NameRef::object(&raw const name).internal_op_arrow_const_e867b().op_arrow()) {
                    // When PrivateNames are added to an object, they are by definition
                    // non-enumerable.
                    attrs = DONT_ENUM;
                }
                Self::LookupTransition(ret, this, receiver_map, name, holder, attrs);
                return;
            }
            // Don't lookup private symbols on the prototype chain.
            if Name::IsAnyPrivate(NameRef::object(&raw const name).internal_op_arrow_const_e867b().op_arrow()) {
                Self::Invalid(ret, this);
                return;
            }
            // Walk up the prototype chain.
            // Load the map's prototype's map to guarantee that every time we use it,
            // we use the same Map.
            let prototype = MapRef::prototype(&raw const map, Self::broker(this));
            let map_prototype_map = HeapObjectRef::map(&raw const prototype, Self::broker(this));
            if !MapRef::IsJSObjectMap(&raw const map_prototype_map) {
                // Don't allow proxies on the prototype chain.
                if !ObjectRef::IsNull(&raw const prototype.base) {
                    Self::Invalid(ret, this);
                    return;
                }
                if dictionary_prototype_on_chain {
                    // TODO(v8:11248) See earlier comment about
                    // dictionary_prototype_on_chain. We don't support absent properties
                    // with dictionary mode prototypes on the chain, either. This is again
                    // just due to how we currently deal with dependencies for dictionary
                    // properties during finalization.
                    Self::Invalid(ret, this);
                    return;
                }
                // Store to property not found on the receiver or any prototype, we need
                // to transition to a new data property.
                // Implemented according to ES6 section 9.1.9 [[Set]] (P, V, Receiver)
                if access_mode == access_mode::kStore {
                    Self::LookupTransition(ret, this, receiver_map, name, holder, NONE);
                    return;
                }
                // The property was not found (access returns undefined or throws
                // depending on the language mode of the load operation.
                // Implemented according to ES6 section 9.1.8 [[Get]] (P, Receiver)
                PropertyAccessInfo::NotFound(ret, Self::zone(this), receiver_map, holder);
                return;
            }
            rt::check!(ObjectRef::IsJSObject(&raw const prototype.base), V8_Fatal, c"prototype.IsJSObject()");
            holder = OptionalRef::<JSObjectRef>::new_JSObjectRef(ObjectRef::AsJSObject(&raw const prototype.base));
            map = map_prototype_map;
            if !CanInlinePropertyAccess(map, access_mode) {
                Self::Invalid(ret, this);
                return;
            }
            // Successful lookup on prototype chain needs to guarantee that all the
            // prototypes up to the holder have stable maps, except for dictionary-mode
            // prototypes. We currently do this by taking a
            // DependOnStablePrototypeChains dependency in the caller.
            //
            // TODO(jgruber): This is brittle and easy to miss. Consider a refactor
            // that moves the responsibility of taking the dependency into
            // AccessInfoFactory.
        }
    }

    /// Merge the given {infos} to a single one and record any dependencies. If the
    /// merge is not possible, the result has kind {kInvalid} and no dependencies
    /// are recorded.
    pub unsafe fn FinalizePropertyAccessInfosAsOne(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        access_infos: *mut ZoneVector<PropertyAccessInfo>,
        access_mode: AccessMode,
    ) {
        let mut merged_access_infos = ZoneVector::<PropertyAccessInfo>::new(Self::zone(this));
        {
            rt::local!(t_1, ZoneVector<PropertyAccessInfo>);
            ZoneVector::<PropertyAccessInfo>::ctor_ZoneVector_PropertyAccessInfo_ref(t_1, access_infos);
            Self::MergePropertyAccessInfos(this, t_1, access_mode, &raw mut merged_access_infos);
        }
        if ZoneVector::<PropertyAccessInfo>::size(&raw const merged_access_infos) == 1 {
            let result = ZoneVector::<PropertyAccessInfo>::front(&raw mut merged_access_infos);
            if !PropertyAccessInfo::IsInvalid(result) {
                PropertyAccessInfo::RecordDependencies(result, Self::dependencies(this));
                PropertyAccessInfo::compiler_ctor_PropertyAccessInfo_ref_68478(ret, result);
                return;
            }
        }
        Self::Invalid(ret, this);
    }
}

impl PropertyAccessInfo {
    pub unsafe fn RecordDependencies(this: *mut Self, dependencies: *mut CompilationDependencies) {
        for d in rt::values(
            ZoneVector::<*const CompilationDependency>::begin(&raw mut (*this).unrecorded_dependencies_),
            ZoneVector::<*const CompilationDependency>::end(&raw mut (*this).unrecorded_dependencies_),
        ) {
            CompilationDependencies::RecordDependency(dependencies, d);
        }
        ZoneVector::<*const CompilationDependency>::internal_clear_b4641(&raw mut (*this).unrecorded_dependencies_);
    }
}

impl AccessInfoFactory {
    /// Merge as many of the given {infos} as possible and record any dependencies.
    /// Return false iff any of them was invalid, in which case no dependencies are
    /// recorded.
    /// TODO(neis): Make access_mode part of access info?
    pub unsafe fn FinalizePropertyAccessInfos(
        this: *const Self,
        access_infos: *mut ZoneVector<PropertyAccessInfo>,
        access_mode: AccessMode,
        result: *mut ZoneVector<PropertyAccessInfo>,
    ) -> bool {
        if ZoneVector::<PropertyAccessInfo>::empty(access_infos) {
            return false;
        }
        {
            rt::local!(t_1, ZoneVector<PropertyAccessInfo>);
            ZoneVector::<PropertyAccessInfo>::ctor_ZoneVector_PropertyAccessInfo_ref(t_1, access_infos);
            Self::MergePropertyAccessInfos(this, t_1, access_mode, result);
        }
        for info in
            rt::each(ZoneVector::<PropertyAccessInfo>::begin(result), ZoneVector::<PropertyAccessInfo>::end(result))
        {
            if PropertyAccessInfo::IsInvalid(info) {
                return false;
            }
        }
        for info in
            rt::each(ZoneVector::<PropertyAccessInfo>::begin(result), ZoneVector::<PropertyAccessInfo>::end(result))
        {
            PropertyAccessInfo::RecordDependencies(info, Self::dependencies(this));
        }
        true
    }

    pub unsafe fn MergePropertyAccessInfos(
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
                if PropertyAccessInfo::Merge(ot, it, access_mode, Self::zone(this)) {
                    merged = true;
                    break;
                }
                ot = ot.add(1);
            }
            if !merged {
                ZoneVector::<PropertyAccessInfo>::internal_push_back_PropertyAccessInfo_ref_4b8a3(result, it);
            }
            it = it.add(1);
        }
        rt::check!(!ZoneVector::<PropertyAccessInfo>::empty(result), V8_Fatal, c"!result->empty()");
    }

    pub unsafe fn dependencies(this: *const Self) -> *mut CompilationDependencies {
        JSHeapBroker::dependencies(Self::broker(this))
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSHeapBroker::isolate(Self::broker(this)) }
}

pub unsafe fn GeneralizeElementsKind(mut this_kind: ElementsKind, mut that_kind: ElementsKind) -> Maybe<u8> {
    if IsHoleyElementsKind(this_kind) {
        that_kind = GetHoleyElementsKind(that_kind);
    } else if IsHoleyElementsKind(that_kind) {
        this_kind = GetHoleyElementsKind(this_kind);
    }
    if this_kind == that_kind {
        return v8_Just_T_140_d378b::<ElementsKind>(this_kind);
    }
    if IsDoubleElementsKind(that_kind) == IsDoubleElementsKind(this_kind) {
        if IsMoreGeneralElementsKindTransition(that_kind, this_kind) {
            return v8_Just_T_140_d378b::<ElementsKind>(this_kind);
        }
        if IsMoreGeneralElementsKindTransition(this_kind, that_kind) {
            return v8_Just_T_140_d378b::<ElementsKind>(that_kind);
        }
    }
    v8_Nothing_135_2a129()
}

impl AccessInfoFactory {
    pub unsafe fn ConsolidateElementLoad(
        ret: *mut __Cr_optional_695cf<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>,
        this: *const Self,
        feedback: *const ElementAccessFeedback,
    ) {
        if ZoneVector::<ZoneVector<MapRef>>::empty(ElementAccessFeedback::transition_groups(feedback)) {
            *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
            return;
        }
        let first_map = *ZoneVector::<MapRef>::front_const(ZoneVector::<ZoneVector<MapRef>>::front_const(
            ElementAccessFeedback::transition_groups(feedback),
        ));
        let instance_type = MapRef::instance_type(&raw const first_map);
        let mut elements_kind = MapRef::elements_kind(&raw const first_map);
        let mut maps = ZoneVector::<MapRef>::new(Self::zone(this));
        let range_1 = ElementAccessFeedback::transition_groups(feedback);
        for group in rt::each(
            ZoneVector::<ZoneVector<MapRef>>::begin_const(range_1),
            ZoneVector::<ZoneVector<MapRef>>::end_const(range_1),
        ) {
            for map in rt::values(ZoneVector::<MapRef>::begin_const(group), ZoneVector::<MapRef>::end_const(group)) {
                if MapRef::instance_type(&raw const map) != instance_type
                    || !MapRef::CanInlineElementAccess(&raw const map)
                {
                    *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                    return;
                }
                if !Maybe::<u8>::v8_To_T_const_78c1d(
                    &GeneralizeElementsKind(elements_kind, MapRef::elements_kind(&raw const map)),
                    &raw mut elements_kind,
                ) {
                    *ret = __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::__Cr_new_5e35f();
                    return;
                }
                ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut maps, &raw const map);
            }
        }
        {
            rt::local!(t_1, ElementAccessInfo);
            ElementAccessInfo::ctor_ZoneVector_MapRef_ref(t_1, &raw mut maps, elements_kind, Self::zone(this));
            __Cr_optional_695cf::<ElementAccessInfo, __optional_move_base_ElementAccessInfo_0>::ctor_ElementAccessInfo_0(ret, t_1);
        }
    }

    pub unsafe fn LookupSpecialFieldAccessor(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        map: MapRef,
        name: NameRef,
    ) {
        // Check for String::length field accessor.
        if MapRef::IsStringMap(&raw const map) {
            if Name::Equals_Isolate_ptr(
                Self::isolate(this),
                DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                PropertyAccessInfo::StringLength(ret, Self::zone(this), map);
                return;
            }
            Self::Invalid(ret, this);
            return;
        }
        if MapRef::IsJSPrimitiveWrapperMap(&raw const map)
            && (MapRef::elements_kind(&raw const map) == FAST_STRING_WRAPPER_ELEMENTS
                || MapRef::elements_kind(&raw const map) == SLOW_STRING_WRAPPER_ELEMENTS)
        {
            if Name::Equals_Isolate_ptr(
                Self::isolate(this),
                DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            ) {
                PropertyAccessInfo::StringWrapperLength(ret, Self::zone(this), map);
                return;
            }
        }
        // Check for special JSObject field accessors. Mirrors
        // Accessors::IsJSObjectFieldAccessor, inlined here to use the snapshotted
        // MapRef instance type rather than reading the live Map.
        if MapRef::IsJSArrayMap(&raw const map)
            && !MapRef::is_dictionary_map(&raw const map)
            && Name::Equals_Isolate_ptr(
                Self::isolate(this),
                DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            )
        {
            let field_index = FieldIndex::ForInObjectOffset(offset_of!(JSArray, length_) as i32, FieldIndex::kTagged);
            let mut field_representation = Representation::Tagged();
            // The JSArray::length property is a smi in the range
            // [0, FixedDoubleArray::kMaxLength] in case of fast double
            // elements, a smi in the range [0, FixedArray::kMaxLength]
            // in case of other fast elements, and [0, kMaxUInt32] in
            // case of other arrays.
            let field_type: Type;
            if IsDoubleElementsKind(MapRef::elements_kind(&raw const map)) {
                field_type = (*(*this).type_cache_).kFixedDoubleArrayLengthType;
                field_representation = Representation::Smi();
            } else if IsFastElementsKind(MapRef::elements_kind(&raw const map)) {
                field_type = (*(*this).type_cache_).kFixedArrayLengthType;
                field_representation = Representation::Smi();
            } else {
                field_type = (*(*this).type_cache_).kJSArrayLengthType;
            }
            // Special fields are always mutable.
            PropertyAccessInfo::DataField(
                ret,
                Self::broker(this),
                Self::zone(this),
                map,
                &mut ZoneVector::<*const CompilationDependency>::new_T_Zone_ptr(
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
        Self::Invalid(ret, this);
    }

    pub unsafe fn LookupSpecialFieldAccessorInHolder(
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
        if (*v8_flags.p()).typed_array_length_loading.to_bool()
            && MapRef::IsJSTypedArrayMap(&raw const receiver_map)
            && !MapRef::IsJSDetachedTypedArrayMap(&raw const receiver_map)
            && !IsRabGsabTypedArrayElementsKind(MapRef::elements_kind(&raw const receiver_map))
            && Name::Equals_Isolate_ptr(
                Self::isolate(this),
                DirectHandle::<Name>::internal_new_T_674_f08ef(NameRef::object(&raw const name)),
                DirectHandle::<Name>::internal_new_T_674_84c5b::<InternalizedString>(
                    FactoryBase::<Factory>::internal_length_string_e82f3(
                        Isolate::factory(Self::isolate(this)) as *mut FactoryBase<Factory>
                    ),
                ),
            )
            && details.location() == property_location::kDescriptor
        {
            let descriptors = Map::instance_descriptors_AcquireLoadTag(
                MapRef::object(&HeapObjectRef::map(&raw const holder.base.base, (*this).broker_))
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                kAcquireLoad,
            );
            let maybe_accessors = DescriptorArray::GetStrongValue(descriptors.op_arrow(), index);
            if IsAccessorPair(maybe_accessors) {
                let accessors = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                    maybe_accessors,
                    SourceLocation::CurrentIfDebug(),
                );
                let maybe_getter = AccessorPair::getter_AcquireLoadTag(accessors.op_arrow(), kAcquireLoad);
                let mut getter = <internal_Tagged_c3d49<JSFunction>>::new();
                if TryCast_JSFunction_Object_Tagged(maybe_getter, &raw mut getter) {
                    if SharedFunctionInfo::HasBuiltinId(JSFunction::shared(getter.op_arrow()).op_arrow())
                        && SharedFunctionInfo::builtin_id(JSFunction::shared(getter.op_arrow()).op_arrow())
                            == builtin::TypedArrayPrototypeLength
                    {
                        if (*v8_flags.p()).turbolev.to_bool()
                            || CompilationDependencies::DependOnArrayBufferDetachingProtector(
                                JSHeapBroker::dependencies((*this).broker_),
                            )
                        {
                            // Maglev and Turbolev will add the ArrayBufferDetachingProtector
                            // dependency themselves and handle the case where they cannot do
                            // so. Turbofan doesn't.
                            CompilationDependencies::DependOnStablePrototypeChain(
                                Self::dependencies(this),
                                receiver_map,
                                kStartAtPrototype,
                                OptionalRef::<JSObjectRef>::new_JSObjectRef(holder),
                            );
                            PropertyAccessInfo::TypedArrayLength(ret, Self::zone(this), receiver_map);
                            return;
                        }
                    }
                }
            }
        }
        Self::Invalid(ret, this);
    }

    pub unsafe fn LookupTransition(
        ret: *mut PropertyAccessInfo,
        this: *const Self,
        map: MapRef,
        name: NameRef,
        holder: OptionalRef<JSObjectRef>,
        attrs: PropertyAttributes,
    ) {
        // Check if the {map} has a data transition with the given {name}.
        let transition = TransitionsAccessor::SearchTransition(
            &mut TransitionsAccessor::new(
                Self::isolate(this),
                MapRef::object(&raw const map).internal_op_deref_const_a21ff(),
                true,
            ),
            NameRef::object(&raw const name).internal_op_deref_const_a21ff(),
            property_kind::kData,
            attrs,
        );
        if transition.base.is_null() {
            Self::Invalid(ret, this);
            return;
        }
        let maybe_transition_map =
            TryMakeRef_Map_Tagged_Map(Self::broker(this), transition, <Flags<u32>>::base_new_fa6b1());
        if !maybe_transition_map.has_value() {
            Self::Invalid(ret, this);
            return;
        }
        let transition_map = maybe_transition_map.compiler_value_const_c8d05();
        let number =
            Map::LastAdded(MapRef::object(&raw const transition_map).internal_op_arrow_const_e867b().op_arrow());
        let descriptors = DirectHandle::<DescriptorArray>::internal_new_T_674_f08ef(DescriptorArrayRef::object(
            &MapRef::instance_descriptors(&raw const transition_map, Self::broker(this)),
        ));
        let details =
            DescriptorArray::GetDetails(descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(), number);
        // Don't bother optimizing stores to read-only properties.
        if details.IsReadOnly() {
            Self::Invalid(ret, this);
            return;
        }
        // TODO(bmeurer): Handle transition to data constant?
        if details.location() != property_location::kField {
            Self::Invalid(ret, this);
            return;
        }
        let details_representation = details.representation();
        if details_representation.IsNone() {
            Self::Invalid(ret, this);
            return;
        }
        let field_index =
            FieldIndex::ForDetails(MapRef::object(&raw const transition_map).internal_op_deref_const_a21ff(), details);
        let mut field_type = Type::NonInternal();
        let mut field_map = OptionalRef::<MapRef>::new();
        let mut unrecorded_dependencies = ZoneVector::<*const CompilationDependency>::new(Self::zone(this));
        if details_representation.IsSmi() {
            field_type = Type::SignedSmall();
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
        } else if details_representation.IsDouble() {
            field_type = (*(*this).type_cache_).kFloat64;
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
        } else if details_representation.IsHeapObject() {
            // Extract the field type from the property details (make sure its
            // representation is TaggedPointer to reflect the heap object case).
            // TODO(jgruber,v8:7790): Use DescriptorArrayRef instead.
            let descriptors_field_type = JSHeapBroker::CanonicalPersistentHandle_FieldType(
                Self::broker(this),
                DescriptorArray::GetFieldType(
                    descriptors.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    number,
                ),
            );
            let descriptors_field_type_ref = TryMakeRef_Object(
                Self::broker(this),
                Handle::<Object>::new_T_172::<FieldType>(descriptors_field_type),
                <Flags<u32>>::base_new_fa6b1(),
            );
            if !descriptors_field_type_ref.has_value() {
                Self::Invalid(ret, this);
                return;
            }
            if IsNone(descriptors_field_type.internal_op_deref_const_2c754()) {
                // Cleared field-types are pre-monomorphic states. The field type was
                // garbge collected and we need to record an updated type.
                const { assert!(FieldType::kFieldTypesCanBeClearedOnGC) };
                Self::Invalid(ret, this);
                return;
            }
            ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                &raw mut unrecorded_dependencies,
                &mut CompilationDependencies::FieldRepresentationDependencyOffTheRecord(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                    details_representation,
                ),
            );
            if IsClass(descriptors_field_type.internal_op_deref_const_2c754()) {
                ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
                    &raw mut unrecorded_dependencies,
                    &mut CompilationDependencies::FieldTypeDependencyOffTheRecord(
                        Self::dependencies(this),
                        transition_map,
                        transition_map,
                        number,
                        descriptors_field_type_ref.compiler_op_deref_const_636c6(),
                    ),
                );
                // Remember the field map, and try to infer a useful type.
                let maybe_field_map = TryMakeRef_Map_Tagged_Map(
                    Self::broker(this),
                    FieldType::AsClass(descriptors_field_type.internal_op_deref_const_2c754()),
                    <Flags<u32>>::base_new_fa6b1(),
                );
                if !maybe_field_map.has_value() {
                    Self::Invalid(ret, this);
                    return;
                }
                field_map = maybe_field_map;
                // field_type can only be inferred from field_map if it is stable and we
                // add a stability dependency. This happens on use in the access builder.
            }
        }
        ZoneVector::<*const CompilationDependency>::internal_push_back_T_ed28d(
            &raw mut unrecorded_dependencies,
            &mut CompilationDependencies::TransitionDependencyOffTheRecord(Self::dependencies(this), transition_map),
        );
        // Transitioning stores *may* store to const fields. The resulting
        // DataConstant access infos can be distinguished from later, i.e. redundant,
        // stores to the same constant field by the presence of a transition map.

        let constness = MapRef::GetPropertyDetails(&raw const transition_map, (*this).broker_, number).constness();
        match constness {
            property_constness::kConst => {
                let mut constness_dep = CompilationDependencies::FieldConstnessDependencyOffTheRecord(
                    Self::dependencies(this),
                    transition_map,
                    transition_map,
                    number,
                );
                if constness_dep.__Cr_to_bool_const_b2e93() {
                    ZoneVector::<*const CompilationDependency>::internal_push_back_T_8c5cf(
                        &raw mut unrecorded_dependencies,
                        __Cr_optional_15d95::<*const CompilationDependency>::__Cr_op_deref_67575(
                            &raw mut constness_dep,
                        ),
                    );
                    PropertyAccessInfo::FastDataConstant(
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
                        OptionalRef::<MapRef>::new_MapRef(transition_map),
                    );
                    return;
                }
                PropertyAccessInfo::Invalid(ret, Self::zone(this));
                return;
            }
            property_constness::kMutable => {
                PropertyAccessInfo::DataField(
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
                    OptionalRef::<MapRef>::new_MapRef(transition_map),
                );
                return;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// This class encapsulates all information required to access a certain element.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementAccessInfo {
    pub elements_kind_: ElementsKind,
    pub string_keys_: bool,
    pub lookup_start_object_maps_: ZoneVector<MapRef>,
    pub transition_sources_: ZoneVector<MapRef>,
    pub accessor_: OptionalRef<ObjectRef>,
    pub target_: OptionalRef<ObjectRef>,
}

impl ElementAccessInfo {
    #[inline]
    pub unsafe fn compiler_ctor_ElementAccessInfo_ref_b2bd2(this: *mut Self, p1: *const Self) {
        (*this).elements_kind_ = (*p1).elements_kind_;
        (*this).string_keys_ = (*p1).string_keys_;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            &raw const (*p1).lookup_start_object_maps_,
        );
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).transition_sources_,
            &raw const (*p1).transition_sources_,
        );
        (*this).accessor_ = (*p1).accessor_;
        (*this).target_ = (*p1).target_;
    }

    #[inline]
    pub unsafe fn compiler_ctor_ElementAccessInfo_ref_e5dbb(this: *mut Self, p1: *mut Self) {
        (*this).elements_kind_ = (*p1).elements_kind_;
        (*this).string_keys_ = (*p1).string_keys_;
        ZoneVector::<MapRef>::internal_ctor_T_526a1(
            &raw mut (*this).lookup_start_object_maps_,
            &raw mut (*p1).lookup_start_object_maps_,
        );
        ZoneVector::<MapRef>::internal_ctor_T_526a1(
            &raw mut (*this).transition_sources_,
            &raw mut (*p1).transition_sources_,
        );
        (*this).accessor_ = (*p1).accessor_;
        (*this).target_ = (*p1).target_;
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind_ }

    #[inline]
    pub unsafe fn lookup_start_object_maps(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).lookup_start_object_maps_
    }

    #[inline]
    pub unsafe fn transition_sources(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).transition_sources_
    }

    #[inline]
    pub unsafe fn AddTransitionSource(this: *mut Self, map: MapRef) {
        let _cmp = CmpEQImpl_usize_i32(ZoneVector::<MapRef>::size(&raw const (*this).lookup_start_object_maps_), 1);
        rt::check!(_cmp, V8_Fatal, c"lookup_start_object_maps_.size() == 1");
        rt::check!(!Self::is_proxy_on_prototype(this), V8_Fatal, c"!is_proxy_on_prototype()");
        ZoneVector::<MapRef>::internal_push_back_T_8c5cf(&raw mut (*this).transition_sources_, &raw const map);
    }

    /// Indicates whether this {ElementAccessInfo} is for the standard case
    /// where elements are directly on the receiver, or the special case where
    /// Proxy traps found on the prototype chain are handling the access.
    #[inline]
    pub unsafe fn is_proxy_on_prototype(this: *const Self) -> bool {
        // Either both of {accessor_} and {target_} must be present, or neither.
        (*this).accessor_.has_value()
    }

    /// Only for Proxy-on-Prototype mode: records whether the Proxy trap expects
    /// string keys or integer keys.
    #[inline]
    pub unsafe fn string_keys(this: *const Self) -> bool { (*this).string_keys_ }

    #[inline]
    pub unsafe fn accessor(this: *const Self) -> OptionalRef<ObjectRef> { (*this).accessor_ }

    #[inline]
    pub unsafe fn target(this: *const Self) -> OptionalRef<ObjectRef> { (*this).target_ }
}

/// This class encapsulates all information required to access a certain
/// object property, either on the object itself or on the prototype chain.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccessInfo {
    /// Members used for fast and dictionary mode holders:
    pub kind_: PropertyAccessInfo_Kind,
    pub lookup_start_object_maps_: ZoneVector<MapRef>,
    pub constant_: OptionalRef<ObjectRef>,
    pub holder_: OptionalRef<JSObjectRef>,
    pub api_holder_: OptionalRef<JSObjectRef>,
    /// Members only used for fast mode holders:
    pub unrecorded_dependencies_: ZoneVector<*const CompilationDependency>,
    pub transition_map_: OptionalRef<MapRef>,
    pub field_index_: FieldIndex,
    pub field_representation_: Representation,
    pub field_type_: Type,
    pub field_owner_map_: OptionalRef<MapRef>,
    pub field_map_: OptionalRef<MapRef>,
    /// Members only used for dictionary mode holders:
    pub dictionary_index_: InternalIndex,
    pub name_: OptionalRef<NameRef>,
    /// Members only used for kTypedArrayLength:
    pub elements_kind_: ElementsKind,
}

impl PropertyAccessInfo {
    #[inline]
    pub unsafe fn compiler_ctor_PropertyAccessInfo_ref_68478(this: *mut Self, p1: *const Self) {
        (*this).kind_ = (*p1).kind_;
        ZoneVector::<MapRef>::internal_ctor_T_c54d3(
            &raw mut (*this).lookup_start_object_maps_,
            &raw const (*p1).lookup_start_object_maps_,
        );
        (*this).constant_ = (*p1).constant_;
        (*this).holder_ = (*p1).holder_;
        (*this).api_holder_ = (*p1).api_holder_;
        ZoneVector::<*const CompilationDependency>::internal_ctor_T_c54d3(
            &raw mut (*this).unrecorded_dependencies_,
            &raw const (*p1).unrecorded_dependencies_,
        );
        (*this).transition_map_ = (*p1).transition_map_;
        (*this).field_index_ = (*p1).field_index_;
        (*this).field_representation_ = (*p1).field_representation_;
        (*this).field_type_ = (*p1).field_type_;
        (*this).field_owner_map_ = (*p1).field_owner_map_;
        (*this).field_map_ = (*p1).field_map_;
        (*this).dictionary_index_ = (*p1).dictionary_index_;
        (*this).name_ = (*p1).name_;
        (*this).elements_kind_ = (*p1).elements_kind_;
    }

    #[inline]
    pub unsafe fn compiler_ctor_PropertyAccessInfo_ref_8bb63(this: *mut Self, p1: *mut Self) {
        (*this).kind_ = (*p1).kind_;
        ZoneVector::<MapRef>::internal_ctor_T_526a1(
            &raw mut (*this).lookup_start_object_maps_,
            &raw mut (*p1).lookup_start_object_maps_,
        );
        (*this).constant_ = (*p1).constant_;
        (*this).holder_ = (*p1).holder_;
        (*this).api_holder_ = (*p1).api_holder_;
        ZoneVector::<*const CompilationDependency>::internal_ctor_T_526a1(
            &raw mut (*this).unrecorded_dependencies_,
            &raw mut (*p1).unrecorded_dependencies_,
        );
        (*this).transition_map_ = (*p1).transition_map_;
        (*this).field_index_ = (*p1).field_index_;
        (*this).field_representation_ = (*p1).field_representation_;
        (*this).field_type_ = (*p1).field_type_;
        (*this).field_owner_map_ = (*p1).field_owner_map_;
        (*this).field_map_ = (*p1).field_map_;
        (*this).dictionary_index_ = (*p1).dictionary_index_;
        (*this).name_ = (*p1).name_;
        (*this).elements_kind_ = (*p1).elements_kind_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).kind_ = (*p1).kind_;
        ZoneVector::<MapRef>::internal_op_assign_T_fa537(
            &raw mut (*this).lookup_start_object_maps_,
            &raw const (*p1).lookup_start_object_maps_,
        );
        (*this).constant_ = (*p1).constant_;
        (*this).holder_ = (*p1).holder_;
        (*this).api_holder_ = (*p1).api_holder_;
        ZoneVector::<*const CompilationDependency>::internal_op_assign_T_fa537(
            &raw mut (*this).unrecorded_dependencies_,
            &raw const (*p1).unrecorded_dependencies_,
        );
        (*this).transition_map_ = (*p1).transition_map_;
        (*this).field_index_ = (*p1).field_index_;
        (*this).field_representation_ = (*p1).field_representation_;
        (*this).field_type_ = (*p1).field_type_;
        (*this).field_owner_map_ = (*p1).field_owner_map_;
        (*this).field_map_ = (*p1).field_map_;
        (*this).dictionary_index_ = (*p1).dictionary_index_;
        (*this).name_ = (*p1).name_;
        (*this).elements_kind_ = (*p1).elements_kind_;
        this
    }
}

pub type PropertyAccessInfo_Kind = u32;
impl PropertyAccessInfo {
    pub const kInvalid: PropertyAccessInfo_Kind = 0;
    pub const kNotFound: PropertyAccessInfo_Kind = 1;
    pub const kDataField: PropertyAccessInfo_Kind = 2;
    pub const kFastDataConstant: PropertyAccessInfo_Kind = 3;
    pub const kDictionaryDataField: PropertyAccessInfo_Kind = 4;
    pub const kDictionaryProtoDataConstant: PropertyAccessInfo_Kind = 5;
    pub const kFastAccessorConstant: PropertyAccessInfo_Kind = 6;
    pub const kDictionaryProtoAccessorConstant: PropertyAccessInfo_Kind = 7;
    pub const kModuleExport: PropertyAccessInfo_Kind = 8;
    pub const kStringLength: PropertyAccessInfo_Kind = 9;
    pub const kStringWrapperLength: PropertyAccessInfo_Kind = 10;
    pub const kTypedArrayLength: PropertyAccessInfo_Kind = 11;

    #[inline]
    pub unsafe fn IsInvalid(this: *const Self) -> bool { Self::kind(this) == Self::kInvalid }

    #[inline]
    pub unsafe fn IsNotFound(this: *const Self) -> bool { Self::kind(this) == Self::kNotFound }

    #[inline]
    pub unsafe fn IsFastDataConstant(this: *const Self) -> bool { Self::kind(this) == Self::kFastDataConstant }

    #[inline]
    pub unsafe fn IsFastAccessorConstant(this: *const Self) -> bool { Self::kind(this) == Self::kFastAccessorConstant }

    #[inline]
    pub unsafe fn IsModuleExport(this: *const Self) -> bool { Self::kind(this) == Self::kModuleExport }

    #[inline]
    pub unsafe fn IsStringLength(this: *const Self) -> bool { Self::kind(this) == Self::kStringLength }

    #[inline]
    pub unsafe fn IsStringWrapperLength(this: *const Self) -> bool { Self::kind(this) == Self::kStringWrapperLength }

    #[inline]
    pub unsafe fn IsTypedArrayLength(this: *const Self) -> bool { Self::kind(this) == Self::kTypedArrayLength }

    #[inline]
    pub unsafe fn IsDictionaryDataField(this: *const Self) -> bool { Self::kind(this) == Self::kDictionaryDataField }

    #[inline]
    pub unsafe fn IsDictionaryProtoDataConstant(this: *const Self) -> bool {
        Self::kind(this) == Self::kDictionaryProtoDataConstant
    }

    #[inline]
    pub unsafe fn IsDictionaryProtoAccessorConstant(this: *const Self) -> bool {
        Self::kind(this) == Self::kDictionaryProtoAccessorConstant
    }

    #[inline]
    pub unsafe fn HasTransitionMap(this: *const Self) -> bool { Self::transition_map(this).has_value() }

    #[inline]
    pub unsafe fn HasDictionaryHolder(this: *const Self) -> bool {
        (*this).kind_ == Self::kDictionaryDataField
            || (*this).kind_ == Self::kDictionaryProtoDataConstant
            || (*this).kind_ == Self::kDictionaryProtoAccessorConstant
    }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> PropertyAccessInfo_Kind { (*this).kind_ }

    /// The object where the property definition was found.
    #[inline]
    pub unsafe fn holder(this: *const Self) -> OptionalRef<JSObjectRef> {
        // TODO(neis): There was a CHECK here that tries to protect against
        // using the access info without recording its dependencies first.
        // Find a more suitable place for it.
        (*this).holder_
    }

    #[inline]
    pub unsafe fn transition_map(this: *const Self) -> OptionalRef<MapRef> { (*this).transition_map_ }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> OptionalRef<ObjectRef> { (*this).constant_ }

    #[inline]
    pub unsafe fn field_index(this: *const Self) -> FieldIndex { (*this).field_index_ }

    #[inline]
    pub unsafe fn field_type(this: *const Self) -> Type { (*this).field_type_ }

    #[inline]
    pub unsafe fn field_representation(this: *const Self) -> Representation { (*this).field_representation_ }

    #[inline]
    pub unsafe fn field_map(this: *const Self) -> OptionalRef<MapRef> { (*this).field_map_ }

    #[inline]
    pub unsafe fn lookup_start_object_maps(this: *const Self) -> *const ZoneVector<MapRef> {
        &raw const (*this).lookup_start_object_maps_
    }

    #[inline]
    pub unsafe fn dictionary_index(this: *const Self) -> InternalIndex { (*this).dictionary_index_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_.compiler_value_const_191ad() }

    #[inline]
    pub unsafe fn set_elements_kind(this: *mut Self, elements_kind: ElementsKind) {
        (*this).elements_kind_ = elements_kind;
    }

    #[inline]
    pub unsafe fn elements_kind(this: *const Self) -> ElementsKind { (*this).elements_kind_ }
}

/// Factory class for {ElementAccessInfo}s and {PropertyAccessInfo}s.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessInfoFactory {
    pub broker_: *mut JSHeapBroker,
    pub type_cache_: *const TypeCache,
    pub zone_: *mut Zone,
}

pub type AccessInfoFactory_KeyType = i32;
pub mod access_info_factory_key_type {
    pub const kString: i32 = 0;
    pub const kIndex: i32 = 1;
}

impl AccessInfoFactory {
    #[inline]
    pub unsafe fn Invalid(ret: *mut PropertyAccessInfo, this: *const Self) {
        PropertyAccessInfo::Invalid(ret, Self::zone(this));
    }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}
