// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-updater.cc, src/objects/map-updater.h

use crate::imports::stdout;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::max::max_i32;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::base::logging::{CmpEQImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::{SmallVector_Tagged_Map_16, SmallVector_Tagged_Map_64};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowGarbageCollection};
use crate::src::common::globals::{
    ConcurrencyMode, IsConcurrent, allocation_type, concurrency_mode, kReleaseStore, kTaggedSize,
};
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::base::logging::{
    CmpEQImpl_InstanceType_InstanceType, CmpEQImpl_PropertyKind_PropertyKind,
    base_CmpEQImpl_State_State_State_State_424_aa97b,
};
use crate::src::copies::lib::__functional::function::__Cr_function_fn_4630d;
use crate::src::copies::lib::__optional::optional::{optional_InstanceType, optional_Tagged_Map};
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_DescriptorArray, DirectHandle_FieldType, DirectHandle_HeapObject, DirectHandle_JSPrototype,
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_Symbol, Handle_Map,
    direct_handle_DescriptorArray, direct_handle_FieldType, direct_handle_JSPrototype, direct_handle_Map,
    direct_handle_Object, direct_handle_Symbol, handle_Map, indirect_handle_Map,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_FieldType, MaybeDirectHandle_Map, MaybeDirectHandle_Object};
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::objects::casting::{Cast_Map_HeapObject_Tagged, Cast_Map_Object_Tagged, Cast_String__Name_Tagged};
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::{
    DICTIONARY_ELEMENTS, ElementsKind, IsMoreGeneralElementsKindTransition, IsTransitionableFastElementsKind,
    SLOW_SLOPPY_ARGUMENTS_ELEMENTS, SLOW_STRING_WRAPPER_ELEMENTS,
};
use crate::src::objects::field_type::{FieldType, IsClass};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{IsMap_Tagged_HeapObject, IsString_Tagged_HeapObject};
use crate::src::objects::instance_type::{InstanceType, JS_DETACHED_TYPED_ARRAY_TYPE, JS_TYPED_ARRAY_TYPE};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::keys::FastKeyAccumulator;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{Brief, CLEAR_INOBJECT_PROPERTIES, Object, op_shl};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::property::{Descriptor, op_shl_PropertyAttributes_ref};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{
    FROZEN, FieldStorageLocation, GeneralizeConstness, IsGeneralizableTo, IsGeneralizableTo_PropertyConstness, NONE,
    PropertyAttributes, PropertyConstness, PropertyDetails, PropertyKind, PropertyLocation, READ_ONLY, Representation,
    SEALED, property_constness, property_kind, property_location,
};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_FieldType, Tagged_Map, Tagged_Name, Tagged_Object, Tagged_Symbol};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::ostreams::OFStream;

#[inline]
pub unsafe fn EqualImmutableValues(obj1: Tagged_Object, obj2: Tagged_Object) -> bool {
    if obj1.base.op_eq_1_usize(obj2.base) {
        return true;
    }
    // TODO(ishell): compare AccessorPairs.
    false
}

pub unsafe fn GeneralizeFieldType(
    rep1: Representation,
    type1: DirectHandle_FieldType,
    rep2: Representation,
    type2: DirectHandle_FieldType,
    isolate: *mut Isolate,
) -> DirectHandle_FieldType {
    if FieldType::NowIs_DirectHandle_FieldType(type1.op_deref(), type2) {
        return type2;
    }
    if FieldType::NowIs_DirectHandle_FieldType(type2.op_deref(), type1) {
        return type1;
    }
    FieldType::Any_Isolate_ptr(isolate)
}

pub unsafe fn PrintGeneralization(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    file: *mut _IO_FILE,
    reason: *const i8,
    modify_index: InternalIndex,
    split: i32,
    descriptors: i32,
    descriptor_to_field: bool,
    old_representation: Representation,
    new_representation: Representation,
    old_constness: PropertyConstness,
    new_constness: PropertyConstness,
    old_field_type: MaybeDirectHandle_FieldType,
    old_value: MaybeDirectHandle_Object,
    new_field_type: MaybeDirectHandle_FieldType,
    new_value: MaybeDirectHandle_Object,
) {
    rt::large!(os, OFStream);
    OFStream::ctor(os, file);
    let _os = rt::guard(os);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"[generalizing]".as_ptr());
    let name = DescriptorArray::GetKey(
        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
        modify_index,
    );
    if IsString_Tagged_HeapObject(name.base) {
        String_::PrintOn__IO_FILE_ptr(
            Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow(),
            file,
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"{symbol ".as_ptr()),
                name.base.base.ptr() as *mut rt::c_void,
            ),
            c"}".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c":".as_ptr());
    if descriptor_to_field {
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"c".as_ptr());
    } else {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, old_representation.Mnemonic()),
            c"{".as_ptr(),
        );
        if old_field_type.is_null() {
            op_shl(os as *mut ostream, &Brief::new_1(old_value.ToHandleChecked().op_deref().base));
        } else {
            FieldType::PrintTo(old_field_type.ToHandleChecked().op_deref(), os as *mut ostream);
        }
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::property::op_shl(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c";".as_ptr()),
                old_constness,
            ),
            c"}".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"->".as_ptr()),
            new_representation.Mnemonic(),
        ),
        c"{".as_ptr(),
    );
    if new_field_type.is_null() {
        op_shl(os as *mut ostream, &Brief::new_1(new_value.ToHandleChecked().op_deref().base));
    } else {
        FieldType::PrintTo(new_field_type.ToHandleChecked().op_deref(), os as *mut ostream);
    }
    op_shl_char_traits_i8_i8_ptr(
        crate::src::objects::property::op_shl(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c";".as_ptr()),
            new_constness,
        ),
        c"} (".as_ptr(),
    );
    if rt::strlen(reason) > 0 {
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, reason);
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"+".as_ptr()),
                descriptors.wrapping_sub(split),
            ),
            c" maps".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c") [".as_ptr());
    JavaScriptFrame::PrintTop(isolate, file, false, true);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"]\n".as_ptr());
}

impl MapUpdater {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, old_map: DirectHandle_Map) {
        (*this).isolate_ = isolate;
        (*this).old_map_ = old_map;
        (*this).old_descriptors_ = DirectHandle_DescriptorArray::new(
            Map::instance_descriptors(old_map.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        (*this).root_map_ = Handle_Map::new();
        (*this).target_map_ = Handle_Map::new();
        (*this).result_map_ = Handle_Map::new();
        (*this).old_nof_ = Map::NumberOfOwnDescriptors((*this).old_map_.op_arrow().op_arrow().op_arrow());
        (*this).has_integrity_level_transition_ = false;
        (*this).integrity_level_ = NONE;
        (*this).integrity_level_symbol_ = DirectHandle_Symbol::new();
        (*this).integrity_source_map_ = DirectHandle_Map::new();
        (*this).state_ = Self::kInitialized;
        (*this).new_elements_kind_ = Map::elements_kind((*this).old_map_.op_arrow().op_arrow().op_arrow());
        (*this).new_instance_type_ = Map::instance_type((*this).old_map_.op_arrow().op_arrow().op_arrow());
        (*this).is_transitionable_fast_elements_kind_ = IsTransitionableFastElementsKind((*this).new_elements_kind_);
        (*this).new_prototype_ = DirectHandle_JSPrototype::new();
        (*this).modified_descriptor_ = InternalIndex::NotFound();
        (*this).new_kind_ = property_kind::kData;
        (*this).new_attributes_ = NONE;
        (*this).new_constness_ = property_constness::kMutable;
        (*this).new_location_ = property_location::kField;
        (*this).new_representation_ = Representation::None_();
        (*this).new_field_type_ = DirectHandle_FieldType::new();
    }

    #[inline]
    pub unsafe fn GetKey(this: *const Self, descriptor: InternalIndex) -> Tagged_Name {
        DescriptorArray::GetKey((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetDetails(this: *const Self, descriptor: InternalIndex) -> PropertyDetails {
        if descriptor.op_eq((*this).modified_descriptor_) {
            let mut attributes = (*this).new_attributes_;
            // If the original map was sealed or frozen, let's use the old
            // attributes so that we follow the same transition path as before.
            // Note that the user could not have changed the attributes because
            // both seal and freeze make the properties non-configurable. An exception
            // is transitioning from [[Writable]] = true to [[Writable]] = false (this
            // is allowed for frozen and sealed objects). To support it, we use the new
            // attributes if they have [[Writable]] == false.
            if ((*this).integrity_level_ as i32 == SEALED as i32 || (*this).integrity_level_ as i32 == FROZEN as i32)
                && ((*this).new_attributes_ as i32 & READ_ONLY as i32) == 0
            {
                attributes =
                    DescriptorArray::GetDetails((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), descriptor)
                        .attributes();
            }
            return PropertyDetails::internal_new_PropertyKind_PropertyAttributes_PropertyLocatio_79c96(
                (*this).new_kind_,
                attributes,
                (*this).new_location_,
                (*this).new_constness_,
                (*this).new_representation_,
            );
        }
        DescriptorArray::GetDetails((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self, descriptor: InternalIndex) -> Tagged_Object {
        if descriptor.op_eq((*this).modified_descriptor_) {
            return Tagged_Object::new();
        }
        DescriptorArray::GetStrongValue((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetFieldType(this: *const Self, descriptor: InternalIndex) -> Tagged_FieldType {
        if descriptor.op_eq((*this).modified_descriptor_) {
            return (*this).new_field_type_.op_deref();
        }
        DescriptorArray::GetFieldType((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), descriptor)
    }

    #[inline]
    pub unsafe fn GetOrComputeFieldType(
        this: *const Self,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle_FieldType {
        if location == property_location::kField {
            direct_handle_FieldType(Self::GetFieldType(this, descriptor), (*this).isolate_)
        } else {
            Object::OptimalType(Self::GetValue(this, descriptor), (*this).isolate_, representation)
        }
    }

    #[inline]
    pub unsafe fn GetOrComputeFieldType_DirectHandle_DescriptorArray(
        this: *mut Self,
        descriptors: DirectHandle_DescriptorArray,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle_FieldType {
        if location == property_location::kField {
            direct_handle_FieldType(
                DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), descriptor),
                (*this).isolate_,
            )
        } else {
            Object::OptimalType(
                DescriptorArray::GetStrongValue(descriptors.op_arrow().op_arrow().op_arrow(), descriptor),
                (*this).isolate_,
                representation,
            )
        }
    }

    pub unsafe fn ReconfigureToDataField(
        this: *mut Self,
        descriptor: InternalIndex,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        mut representation: Representation,
        field_type: DirectHandle_FieldType,
    ) -> Handle_Map {
        let mut mutex_guard = rt::room!(ParkedMutexGuardIf);
        ParkedMutexGuardIf::ctor_LocalIsolate_ptr(
            &raw mut mutex_guard,
            Isolate::main_thread_local_isolate((*this).isolate_),
            Isolate::map_updater_access((*this).isolate_),
            true,
        );
        let _mutex_guard = rt::guard(&raw mut mutex_guard);
        (*this).modified_descriptor_ = descriptor;
        (*this).new_kind_ = property_kind::kData;
        (*this).new_attributes_ = attributes;
        (*this).new_location_ = property_location::kField;
        let old_details = DescriptorArray::GetDetails(
            (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
            (*this).modified_descriptor_,
        );
        // If property kind is not reconfigured merge the result with
        // representation/field type from the old descriptor.
        if old_details.kind() == (*this).new_kind_ {
            (*this).new_constness_ = GeneralizeConstness(constness, old_details.constness());
            let old_representation: Representation = old_details.representation();
            (*this).new_representation_ = Representation::generalize(&raw mut representation, old_representation);
            let old_field_type = Self::GetOrComputeFieldType_DirectHandle_DescriptorArray(
                this,
                (*this).old_descriptors_,
                (*this).modified_descriptor_,
                old_details.location(),
                (*this).new_representation_,
            );
            (*this).new_field_type_ = GeneralizeFieldType(
                old_representation,
                old_field_type,
                (*this).new_representation_,
                field_type,
                (*this).isolate_,
            );
        } else {
            // We don't know if this is a first property kind reconfiguration
            // and we don't know which value was in this property previously
            // therefore we can't treat such a property as constant.
            (*this).new_constness_ = property_constness::kMutable;
            (*this).new_representation_ = representation;
            (*this).new_field_type_ = field_type;
        }
        Map::GeneralizeIfCanHaveTransitionableFastElementsKind(
            (*this).isolate_,
            Map::instance_type((*this).old_map_.op_arrow().op_arrow().op_arrow()),
            &raw mut (*this).new_representation_,
            &raw mut (*this).new_field_type_,
        );
        if Self::TryReconfigureToDataFieldInplace(this) as i32 == Self::kEnd as i32 {
            return (*this).result_map_;
        }
        if Self::FindRootMap(this) as i32 == Self::kEnd as i32 {
            return (*this).result_map_;
        }
        if Self::FindTargetMap(this) as i32 == Self::kEnd as i32 {
            return (*this).result_map_;
        }
        if Self::ConstructNewMap(this) as i32 == Self::kAtIntegrityLevelSource as i32 {
            Self::ConstructNewMapWithIntegrityLevelTransition(this);
        }
        let _cmp = base_CmpEQImpl_State_State_State_State_424_aa97b(Self::kEnd, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"kEnd == state_");
        (*this).result_map_
    }

    pub unsafe fn ReconfigureElementsKind(this: *mut Self, elements_kind: ElementsKind) -> DirectHandle_Map {
        (*this).new_elements_kind_ = elements_kind;
        (*this).is_transitionable_fast_elements_kind_ = IsTransitionableFastElementsKind((*this).new_elements_kind_);
        DirectHandle_Map::new_Map(Self::Update(this))
    }

    pub unsafe fn ChangeInstanceType(
        this: *mut Self,
        instance_type_change: MapUpdater_InstanceTypeChange,
    ) -> DirectHandle_Map {
        match instance_type_change {
            map_updater_instance_type_change::kTypedArrayDetaching => {
                let _cmp = CmpEQImpl_InstanceType_InstanceType(
                    Map::instance_type((*this).old_map_.op_arrow().op_arrow().op_arrow()),
                    JS_TYPED_ARRAY_TYPE,
                );
                rt::check!(_cmp, V8_Fatal, c"old_map_->instance_type() == JS_TYPED_ARRAY_TYPE");
                (*this).new_instance_type_ = JS_DETACHED_TYPED_ARRAY_TYPE;
            }
            _ => {}
        }
        DirectHandle_Map::new_Map(Self::Update(this))
    }

    pub unsafe fn ApplyPrototypeTransition(this: *mut Self, prototype: DirectHandle_JSPrototype) -> Handle_Map {
        // Prototype maps are replaced by deprecation when their prototype changes. No
        // need to add a transition.
        if Map::is_prototype_map((*this).old_map_.op_arrow().op_arrow().op_arrow()) {
            return Map::CopyForPrototypeTransition((*this).isolate_, (*this).old_map_, prototype);
        }
        (*this).new_prototype_ = prototype;
        // TODO(olivf): The updated map can have more generic field types than the
        // source map. This is ok, since UpdatePrototype also does an instance
        // migration. If we wanted to avoid the migration for most cases, we could
        // potentially back-propagate generalizations here.
        Self::Update(this)
    }

    pub unsafe fn Update(this: *mut Self) -> Handle_Map {
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::map_updater_access((*this).isolate_)));
        Self::UpdateImpl(this)
    }

    pub unsafe fn UpdateImpl(this: *mut Self) -> Handle_Map {
        if Self::FindRootMap(this) as i32 == Self::kEnd as i32 {
            return (*this).result_map_;
        }
        if Self::FindTargetMap(this) as i32 == Self::kEnd as i32 {
            return (*this).result_map_;
        }
        if Self::ConstructNewMap(this) as i32 == Self::kAtIntegrityLevelSource as i32 {
            Self::ConstructNewMapWithIntegrityLevelTransition(this);
        }
        let _cmp = base_CmpEQImpl_State_State_State_State_424_aa97b(Self::kEnd, (*this).state_);
        rt::check!(_cmp, V8_Fatal, c"kEnd == state_");
        if FlagValues::fast_map_update.to_bool()
            && Map::is_deprecated((*this).old_map_.op_arrow().op_arrow().op_arrow())
        {
            TransitionsAccessor::SetMigrationTarget((*this).isolate_, (*this).old_map_, (*this).result_map_.op_deref());
        }
        (*this).result_map_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegrityLevelTransitionInfo {
    pub has_integrity_level_transition: bool,
    pub integrity_level: PropertyAttributes,
    pub integrity_level_source_map: Tagged_Map,
    pub integrity_level_symbol: Tagged_Symbol,
}

impl IntegrityLevelTransitionInfo {
    #[inline]
    pub unsafe fn new(map: Tagged_Map) -> Self {
        Self {
            has_integrity_level_transition: false,
            integrity_level: NONE,
            integrity_level_source_map: map,
            integrity_level_symbol: Tagged_Symbol::new(),
        }
    }
}

pub unsafe fn DetectIntegrityLevelTransitions(
    map: Tagged_Map,
    isolate: *mut Isolate,
    no_gc: *mut DisallowGarbageCollection,
    cmode: ConcurrencyMode,
) -> IntegrityLevelTransitionInfo {
    let mut info = IntegrityLevelTransitionInfo::new(map);
    let mut previous =
        Cast_Map_HeapObject_Tagged(Map::GetBackPointer(map.op_arrow()), SourceLocation::CurrentIfDebug());
    let mut last_transitions = TransitionsAccessor::new(isolate, previous, IsConcurrent(cmode));
    if !TransitionsAccessor::HasIntegrityLevelTransitionTo(
        &raw mut last_transitions,
        map,
        &raw mut info.integrity_level_symbol,
        &raw mut info.integrity_level,
    ) {
        // The last transition was not integrity level transition - just bail out.
        // This can happen in the following cases:
        // - there are private symbol transitions following the integrity level
        //   transitions (see crbug.com/v8/8854).
        // - there is a getter added in addition to an existing setter (or a setter
        //   in addition to an existing getter).
        return info;
    }
    let mut source_map = previous;
    // Now walk up the back pointer chain and skip all integrity level
    // transitions. If we encounter any non-integrity level transition interleaved
    // with integrity level transitions, just bail out.
    while !Map::is_extensible(source_map.op_arrow()) {
        previous =
            Cast_Map_HeapObject_Tagged(Map::GetBackPointer(source_map.op_arrow()), SourceLocation::CurrentIfDebug());
        let mut transitions = TransitionsAccessor::new(isolate, previous, IsConcurrent(cmode));
        if !TransitionsAccessor::HasIntegrityLevelTransitionTo(
            &raw mut transitions,
            source_map,
            std::ptr::null_mut::<Tagged_Symbol>(),
            std::ptr::null_mut::<PropertyAttributes>(),
        ) {
            return info;
        }
        source_map = previous;
    }
    let _cmp = CmpEQImpl_i32_i32(
        Map::NumberOfOwnDescriptors(map.op_arrow()),
        Map::NumberOfOwnDescriptors(source_map.op_arrow()),
    );
    rt::check!(_cmp, V8_Fatal, c"map->NumberOfOwnDescriptors() == source_map->NumberOfOwnDescriptors()");
    info.has_integrity_level_transition = true;
    info.integrity_level_source_map = source_map;
    info
}

impl MapUpdater {
    // static
    pub unsafe fn TryUpdateNoLock(
        isolate: *mut Isolate,
        old_map: Tagged_Map,
        cmode: ConcurrencyMode,
    ) -> optional_Tagged_Map {
        let mut no_gc = DisallowGarbageCollection::new();
        // Check the state of the root map.
        let mut root_map = Map::FindRootMap(old_map.op_arrow());
        rt::check!(!Map::is_deprecated(root_map.op_arrow()), V8_Fatal, c"!root_map->is_deprecated()");
        if Map::prototype(root_map.op_arrow()).base.base.op_ne_1_usize(Map::prototype(old_map.op_arrow()).base.base) {
            let mut maybe_transition = TransitionsAccessor::GetPrototypeTransition(
                &mut TransitionsAccessor::new(isolate, root_map, IsConcurrent(cmode)),
                Tagged_Object::new_TaggedImpl_1_usize(Map::prototype(old_map.op_arrow()).base.base),
            );
            if !maybe_transition.to_bool() {
                return optional_Tagged_Map::new();
            }
            root_map = *optional_Tagged_Map::op_deref(&raw mut maybe_transition);
        }
        if !Map::EquivalentToForTransition(
            old_map.op_arrow(),
            root_map,
            cmode,
            DirectHandle_HeapObject::new(),
            optional_InstanceType::new(),
        ) {
            return optional_Tagged_Map::new();
        }
        let from_kind = Map::elements_kind(root_map.op_arrow());
        let mut to_kind = Map::elements_kind(old_map.op_arrow());
        let mut info = IntegrityLevelTransitionInfo::new(old_map);
        if !Map::is_extensible(root_map.op_arrow()) && old_map.base.base.op_ne_1_usize(root_map.base.base) {
            return optional_Tagged_Map::new();
        } else if Map::is_extensible(root_map.op_arrow()) != Map::is_extensible(old_map.op_arrow()) {
            info = DetectIntegrityLevelTransitions(old_map, isolate, &raw mut no_gc, cmode);
            // Bail out if there were some private symbol transitions mixed up
            // with the integrity level transitions.
            if !info.has_integrity_level_transition {
                return optional_Tagged_Map::new();
            }
            to_kind = Map::elements_kind(info.integrity_level_source_map.op_arrow());
        }
        if from_kind != to_kind {
            // Try to follow existing elements kind transitions.
            root_map = Map::LookupElementsTransitionMap(root_map.op_arrow(), isolate, to_kind, cmode);
            if root_map.base.is_null() {
                return optional_Tagged_Map::new();
            }
        }
        // Replay the transitions as they were before the integrity level transition.
        let mut result =
            Map::TryReplayPropertyTransitions(root_map.op_arrow(), isolate, info.integrity_level_source_map, cmode);
        if result.base.is_null() {
            return optional_Tagged_Map::new();
        }
        if info.has_integrity_level_transition {
            // Now replay the integrity level transition.
            result = TransitionsAccessor::SearchSpecial(
                &mut TransitionsAccessor::new(isolate, result, IsConcurrent(cmode)),
                info.integrity_level_symbol,
            );
        }
        if result.base.is_null() {
            return optional_Tagged_Map::new();
        }
        // TODO(olivf, 370536107): For investigating crashes. Should become a CHECK
        // again once resolved.
        if Map::elements_kind(old_map.op_arrow()) != Map::elements_kind(result.op_arrow()) {
            Isolate::PushStackTraceAndDie(
                isolate,
                c"elements kind mismatch after map update".as_ptr(),
                old_map.base.address() as *mut rt::c_void,
                result.base.address() as *mut rt::c_void,
                root_map.base.address() as *mut rt::c_void,
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let _cmp = CmpEQImpl_InstanceType_InstanceType(
            Map::instance_type(old_map.op_arrow()),
            Map::instance_type(result.op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"old_map->instance_type() == result->instance_type()");
        optional_Tagged_Map::new_Tagged_Map_0(result)
    }

    pub unsafe fn GeneralizeField(
        this: *mut Self,
        map: DirectHandle_Map,
        modify_index: InternalIndex,
        new_constness: PropertyConstness,
        new_representation: Representation,
        new_field_type: DirectHandle_FieldType,
    ) {
        Self::GeneralizeField_Isolate_ptr(
            (*this).isolate_,
            map,
            modify_index,
            new_constness,
            new_representation,
            new_field_type,
        );
    }

    pub unsafe fn Normalize(this: *mut Self, reason: *const i8) -> MapUpdater_State {
        (*this).result_map_ = Map::internal_Normalize_Isolate_ptr_DirectHandle_Map_InstanceType_Eleme_95b99(
            (*this).isolate_,
            (*this).old_map_,
            (*this).new_instance_type_,
            (*this).new_elements_kind_,
            (*this).new_prototype_,
            CLEAR_INOBJECT_PROPERTIES,
            reason,
        );
        (*this).state_ = Self::kEnd;
        (*this).state_
    }

    // static
    pub unsafe fn CompleteInobjectSlackTracking(isolate: *mut Isolate, initial_map: Tagged_Map) {
        rt::check!(
            IsUndefined_Tagged_HeapObject(Map::GetBackPointer(initial_map.op_arrow())),
            V8_Fatal,
            c"IsUndefined(initial_map->GetBackPointer())"
        );
        let slack = Map::ComputeMinObjectSlack(initial_map.op_arrow(), isolate);
        let mut transitions = TransitionsAccessor::new(isolate, initial_map, false);
        let mut callback = __Cr_function_fn_4630d::new();
        let _callback = rt::guard(&raw mut callback);
        if slack != 0 {
            // Resize the initial map and all maps in its transition tree.
            __Cr_function_fn_4630d::__Cr_op_assign_Lambda_void_Lambda_ref_675_4f7b6(
                &raw mut callback,
                &mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475 { slack },
            );
        } else {
            // Stop slack tracking for this map.
            __Cr_function_fn_4630d::__Cr_op_assign_Lambda_void_Lambda_ref_675_e7251(
                &raw mut callback,
                &mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493 { _empty: 0 },
            );
        }
        {
            // The map_updater_access lock is taken here to guarantee atomicity of all
            // related map changes (instead of guaranteeing only atomicity of each
            // single map change). This is needed e.g. by InstancesNeedsRewriting,
            // which expects certain relations between maps to hold.
            //
            // Note: Avoid locking the full_transition_array_access lock inside this
            // call to TraverseTransitionTree to prevent dependencies between the two
            // locks.
            let _guard = rt::scoped(MutexGuard::new(Isolate::map_updater_access(isolate)));
            TransitionsAccessor::TraverseTransitionTree(&raw mut transitions, &raw const callback);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater_CompleteInobjectSlackTracking_Lambda_475 {
    pub slack: i32,
}

impl MapUpdater_CompleteInobjectSlackTracking_Lambda_475 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged_Map) {
        Map::set_instance_size_ReleaseStoreTag(
            map.op_arrow(),
            Map::InstanceSizeFromSlack(map.op_arrow(), (*this).slack),
            kReleaseStore,
        );
        Map::set_construction_counter(map.op_arrow(), Map::kNoSlackTracking);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater_CompleteInobjectSlackTracking_Lambda_493 {
    pub _empty: u8,
}

impl MapUpdater_CompleteInobjectSlackTracking_Lambda_493 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged_Map) {
        Map::set_construction_counter(map.op_arrow(), Map::kNoSlackTracking);
    }
}

impl MapUpdater {
    pub unsafe fn TryReconfigureToDataFieldInplace(this: *mut Self) -> MapUpdater_State {
        // Updating deprecated maps in-place doesn't make sense.
        if Map::is_deprecated((*this).old_map_.op_arrow().op_arrow().op_arrow()) {
            return (*this).state_;
        }
        if (*this).new_representation_.IsNone() {
            return (*this).state_;
        }
        let old_details = DescriptorArray::GetDetails(
            (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
            (*this).modified_descriptor_,
        );
        if old_details.attributes() as i32 != (*this).new_attributes_ as i32
            || old_details.kind() != (*this).new_kind_
            || old_details.location() != (*this).new_location_
        {
            // These changes can't be done in-place.
            return (*this).state_;
        }
        let old_representation: Representation = old_details.representation();
        if !old_representation.CanBeInPlaceChangedTo((*this).new_representation_) {
            return (*this).state_;
        }
        if (*v8_flags.p()).trace_generalization.to_bool() {
            PrintGeneralization(
                (*this).isolate_,
                (*this).old_map_,
                *stdout.p(),
                c"uninitialized field".as_ptr(),
                (*this).modified_descriptor_,
                (*this).old_nof_,
                (*this).old_nof_,
                false,
                old_representation,
                (*this).new_representation_,
                old_details.constness(),
                (*this).new_constness_,
                MaybeDirectHandle_FieldType::new_FieldType(direct_handle_FieldType(
                    DescriptorArray::GetFieldType(
                        (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
                        (*this).modified_descriptor_,
                    ),
                    (*this).isolate_,
                )),
                MaybeDirectHandle_Object::new(),
                MaybeDirectHandle_FieldType::new_FieldType((*this).new_field_type_),
                MaybeDirectHandle_Object::new(),
            );
        }
        Self::GeneralizeField(
            this,
            (*this).old_map_,
            (*this).modified_descriptor_,
            (*this).new_constness_,
            (*this).new_representation_,
            (*this).new_field_type_,
        );
        (*this).result_map_ = indirect_handle_Map((*this).old_map_, (*this).isolate_);
        (*this).state_ = Self::kEnd;
        (*this).state_
    }

    pub unsafe fn TrySaveIntegrityLevelTransitions(this: *mut Self) -> bool {
        // Figure out the most restrictive integrity level transition (it should
        // be the last one in the transition tree).
        let mut previous = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Cast_Map_HeapObject_Tagged(
                Map::GetBackPointer((*this).old_map_.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            (*this).isolate_,
        );
        let mut integrity_level_symbol = Tagged_Symbol::new();
        let mut last_transitions = TransitionsAccessor::new((*this).isolate_, previous.op_deref(), false);
        if !TransitionsAccessor::HasIntegrityLevelTransitionTo(
            &raw mut last_transitions,
            (*this).old_map_.op_deref(),
            &raw mut integrity_level_symbol,
            &raw mut (*this).integrity_level_,
        ) {
            // The last transition was not integrity level transition - just bail out.
            // This can happen in the following cases:
            // - there are private symbol transitions following the integrity level
            //   transitions (see crbug.com/v8/8854).
            // - there is a getter added in addition to an existing setter (or a setter
            //   in addition to an existing getter).
            return false;
        }
        (*this).integrity_level_symbol_ = direct_handle_Symbol(integrity_level_symbol, (*this).isolate_);
        (*this).integrity_source_map_ = previous;
        // Now walk up the back pointer chain and skip all integrity level
        // transitions. If we encounter any non-integrity level transition interleaved
        // with integrity level transitions, just bail out.
        while !Map::is_extensible((*this).integrity_source_map_.op_arrow().op_arrow().op_arrow()) {
            previous = direct_handle_Map(
                Cast_Map_HeapObject_Tagged(
                    Map::GetBackPointer((*this).integrity_source_map_.op_arrow().op_arrow().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                (*this).isolate_,
            );
            let mut transitions = TransitionsAccessor::new((*this).isolate_, previous.op_deref(), false);
            if !TransitionsAccessor::HasIntegrityLevelTransitionTo(
                &raw mut transitions,
                (*this).integrity_source_map_.op_deref(),
                std::ptr::null_mut::<Tagged_Symbol>(),
                std::ptr::null_mut::<PropertyAttributes>(),
            ) {
                return false;
            }
            (*this).integrity_source_map_ = previous;
        }
        let _cmp = CmpEQImpl_i32_i32(
            Map::NumberOfOwnDescriptors((*this).old_map_.op_arrow().op_arrow().op_arrow()),
            Map::NumberOfOwnDescriptors((*this).integrity_source_map_.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"old_map_->NumberOfOwnDescriptors() == integrity_source_map_->NumberOfOwnDescriptors()"
        );
        (*this).has_integrity_level_transition_ = true;
        (*this).old_descriptors_ = direct_handle_DescriptorArray(
            Map::instance_descriptors((*this).integrity_source_map_.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        true
    }

    pub unsafe fn FindRootMap(this: *mut Self) -> MapUpdater_State {
        if (*this).new_prototype_.is_null() {
            (*this).new_prototype_ = direct_handle_JSPrototype(
                Map::prototype((*this).old_map_.op_arrow().op_arrow().op_arrow()),
                (*this).isolate_,
            );
        }
        // Check the state of the root map.
        (*this).root_map_ =
            handle_Map(Map::FindRootMap((*this).old_map_.op_arrow().op_arrow().op_arrow()), (*this).isolate_);
        let from_kind = Map::elements_kind((*this).root_map_.op_arrow().op_arrow());
        let mut to_kind = (*this).new_elements_kind_;
        rt::check!(
            !Map::is_deprecated((*this).root_map_.op_arrow().op_arrow()),
            V8_Fatal,
            c"!root_map_->is_deprecated()"
        );
        // In this first check allow the root map to have the wrong prototype and
        // instance type, as we will deal with these transitions later.
        if !Map::EquivalentToForTransition(
            (*this).old_map_.op_arrow().op_arrow().op_arrow(),
            (*this).root_map_.op_deref(),
            concurrency_mode::kSynchronous,
            DirectHandle_HeapObject::new_JSPrototype(direct_handle_JSPrototype(
                Map::prototype((*this).root_map_.op_arrow().op_arrow()),
                (*this).isolate_,
            )),
            optional_InstanceType::new_InstanceType_0(Map::instance_type((*this).root_map_.op_arrow().op_arrow())),
        ) {
            return Self::Normalize(this, c"Normalize_NotEquivalent".as_ptr());
        } else if !Map::is_extensible((*this).root_map_.op_arrow().op_arrow())
            && (*this).old_map_.op_deref().base.base.op_ne_1_usize((*this).root_map_.op_deref().base.base)
        {
            return Self::Normalize(this, c"Normalize_PrivateSymbolsOnNonExtensible".as_ptr());
        } else if Map::is_extensible((*this).old_map_.op_arrow().op_arrow().op_arrow())
            != Map::is_extensible((*this).root_map_.op_arrow().op_arrow())
        {
            // We have an integrity level transition in the tree, let us make a note
            // of that transition to be able to replay it later.
            if !Self::TrySaveIntegrityLevelTransitions(this) {
                return Self::Normalize(this, c"Normalize_PrivateSymbolsOnNonExtensible".as_ptr());
            }
            to_kind = Map::elements_kind((*this).integrity_source_map_.op_arrow().op_arrow().op_arrow());
        }
        // TODO(ishell): Add a test for SLOW_SLOPPY_ARGUMENTS_ELEMENTS.
        if from_kind != to_kind
            && to_kind != DICTIONARY_ELEMENTS
            && to_kind != SLOW_STRING_WRAPPER_ELEMENTS
            && to_kind != SLOW_SLOPPY_ARGUMENTS_ELEMENTS
            && !(IsTransitionableFastElementsKind(from_kind) && IsMoreGeneralElementsKindTransition(from_kind, to_kind))
        {
            return Self::Normalize(this, c"Normalize_InvalidElementsTransition".as_ptr());
        }
        let root_nof = Map::NumberOfOwnDescriptors((*this).root_map_.op_arrow().op_arrow());
        if (*this).modified_descriptor_.is_found() && (*this).modified_descriptor_.as_int() < root_nof {
            let old_details = DescriptorArray::GetDetails(
                (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
                (*this).modified_descriptor_,
            );
            if old_details.kind() != (*this).new_kind_
                || old_details.attributes() as i32 != (*this).new_attributes_ as i32
            {
                return Self::Normalize(this, c"Normalize_RootModification1".as_ptr());
            }
            if old_details.location() != property_location::kField {
                return Self::Normalize(this, c"Normalize_RootModification2".as_ptr());
            }
            if !Representation::fits_into(&raw const (*this).new_representation_, old_details.representation()) {
                return Self::Normalize(this, c"Normalize_RootModification4".as_ptr());
            }
            // Modify root map in-place. The GeneralizeField method is a no-op
            // if the {old_map_} is already general enough to hold the requested
            // {new_constness_} and {new_field_type_}.
            Self::GeneralizeField(
                this,
                (*this).old_map_,
                (*this).modified_descriptor_,
                (*this).new_constness_,
                old_details.representation(),
                (*this).new_field_type_,
            );
        }
        // From here on, use the map with correct elements kind and prototype as root
        // map.
        if Map::prototype((*this).root_map_.op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize((*this).new_prototype_.op_deref().base.base)
        {
            let new_root_map_ = Map::TransitionToUpdatePrototype(
                (*this).isolate_,
                DirectHandle_Map::new_Map((*this).root_map_),
                (*this).new_prototype_,
            );
            (*this).root_map_ = new_root_map_;
            // Still allow the instance type to be off as we will update that next.
            if !Map::EquivalentToForTransition(
                (*this).old_map_.op_arrow().op_arrow().op_arrow(),
                (*this).root_map_.op_deref(),
                concurrency_mode::kSynchronous,
                DirectHandle_HeapObject::new_JSPrototype((*this).new_prototype_),
                optional_InstanceType::new_InstanceType_0(Map::instance_type((*this).root_map_.op_arrow().op_arrow())),
            ) {
                return Self::Normalize(this, c"Normalize_NotEquivalent".as_ptr());
            }
        }
        (*this).root_map_ =
            Map::AsElementsKind((*this).isolate_, DirectHandle_Map::new_Map((*this).root_map_), to_kind);
        if Map::instance_type((*this).root_map_.op_arrow().op_arrow()) != (*this).new_instance_type_ {
            let _cmp = CmpEQImpl_InstanceType_InstanceType(
                Map::instance_type((*this).root_map_.op_arrow().op_arrow()),
                JS_TYPED_ARRAY_TYPE,
            );
            rt::check!(_cmp, V8_Fatal, c"root_map_->instance_type() == JS_TYPED_ARRAY_TYPE");
            let _cmp = CmpEQImpl_InstanceType_InstanceType((*this).new_instance_type_, JS_DETACHED_TYPED_ARRAY_TYPE);
            rt::check!(_cmp, V8_Fatal, c"new_instance_type_ == JS_DETACHED_TYPED_ARRAY_TYPE");
            (*this).root_map_ =
                Map::AsDetachedTypedArray((*this).isolate_, DirectHandle_Map::new_Map((*this).root_map_));
        }
        rt::check!(Map::EquivalentToForTransition((*this).old_map_.op_arrow().op_arrow().op_arrow(), (*this).root_map_.op_deref(), concurrency_mode::kSynchronous, DirectHandle_HeapObject::new_JSPrototype((*this).new_prototype_), optional_InstanceType::new_InstanceType_ref_0((*this).new_instance_type_)), V8_Fatal, c"old_map_->EquivalentToForTransition( *root_map_, ConcurrencyMode::kSynchronous, new_prototype_, new_instance_type_)");
        (*this).state_ = Self::kAtRootMap;
        (*this).state_
    }

    pub unsafe fn FindTargetMap(this: *mut Self) -> MapUpdater_State {
        (*this).target_map_ = (*this).root_map_;
        let root_nof = Map::NumberOfOwnDescriptors((*this).root_map_.op_arrow().op_arrow());
        let mut range_1 = InternalIndex_Range::new_usize(root_nof as usize, (*this).old_nof_ as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let old_details = Self::GetDetails(this, i);
            let mut tmp_map = Handle_Map::new();
            let maybe_tmp_map = TransitionsAccessor::SearchTransition_Isolate_ptr(
                (*this).isolate_,
                DirectHandle_Map::new_Map((*this).target_map_),
                Self::GetKey(this, i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.ToHandle_Map(&raw mut tmp_map) {
                break;
            }
            let tmp_descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(tmp_map.op_arrow().op_arrow()),
                (*this).isolate_,
            );
            // Check if target map is incompatible.
            let tmp_details = DescriptorArray::GetDetails(tmp_descriptors.op_arrow().op_arrow().op_arrow(), i);
            if old_details.kind() == property_kind::kAccessor
                && !EqualImmutableValues(
                    Self::GetValue(this, i),
                    DescriptorArray::GetStrongValue(tmp_descriptors.op_arrow().op_arrow().op_arrow(), i),
                )
            {
                // TODO(ishell): mutable accessors are not implemented yet.
                return Self::Normalize(this, c"Normalize_Incompatible".as_ptr());
            }
            if !IsGeneralizableTo(old_details.location(), tmp_details.location()) {
                break;
            }
            let mut tmp_representation: Representation = tmp_details.representation();
            if !Representation::fits_into(&old_details.representation(), tmp_representation) {
                // Try updating the field in-place to a generalized type.
                let generalized = Representation::generalize(&raw mut tmp_representation, old_details.representation());
                if !tmp_representation.CanBeInPlaceChangedTo(generalized) {
                    break;
                }
                tmp_representation = generalized;
            }
            if tmp_details.location() == property_location::kField {
                let old_field_type = Self::GetOrComputeFieldType(this, i, old_details.location(), tmp_representation);
                Self::GeneralizeField(
                    this,
                    DirectHandle_Map::new_Map(tmp_map),
                    i,
                    old_details.constness(),
                    tmp_representation,
                    old_field_type,
                );
            } else {
                // kDescriptor: Check that the value matches.
                if !EqualImmutableValues(
                    Self::GetValue(this, i),
                    DescriptorArray::GetStrongValue(tmp_descriptors.op_arrow().op_arrow().op_arrow(), i),
                ) {
                    break;
                }
            }
            (*this).target_map_ = tmp_map;
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Directly change the map if the target map is more general.
        let target_nof = Map::NumberOfOwnDescriptors((*this).target_map_.op_arrow().op_arrow());
        if target_nof == (*this).old_nof_ {
            if (*this).target_map_.op_deref().base.base.op_ne_1_usize((*this).old_map_.op_deref().base.base) {
                Map::NotifyLeafMapLayoutChange((*this).old_map_.op_arrow().op_arrow().op_arrow(), (*this).isolate_);
            }
            if !(*this).has_integrity_level_transition_ {
                (*this).result_map_ = (*this).target_map_;
                (*this).state_ = Self::kEnd;
                return (*this).state_;
            }
            // We try to replay the integrity level transition here.
            let maybe_transition = TransitionsAccessor::SearchSpecial_Isolate_ptr(
                (*this).isolate_,
                DirectHandle_Map::new_Map((*this).target_map_),
                (*this).integrity_level_symbol_.op_deref(),
            );
            if maybe_transition.ToHandle_Map(&raw mut (*this).result_map_) {
                (*this).state_ = Self::kEnd;
                return (*this).state_;
            }
        }
        // Find the last compatible target map in the transition tree.
        let mut range_2 = InternalIndex_Range::new_usize(target_nof as usize, (*this).old_nof_ as usize);
        let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
        let end_2 = InternalIndex_Range::end(&raw mut range_2);
        while begin_2.op_ne(end_2) {
            let i = InternalIndex::op_deref(&raw mut begin_2);
            let old_details = Self::GetDetails(this, i);
            let mut tmp_map = Handle_Map::new();
            let maybe_tmp_map = TransitionsAccessor::SearchTransition_Isolate_ptr(
                (*this).isolate_,
                DirectHandle_Map::new_Map((*this).target_map_),
                Self::GetKey(this, i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.ToHandle_Map(&raw mut tmp_map) {
                break;
            }
            let tmp_descriptors = DirectHandle_DescriptorArray::new(
                Map::instance_descriptors(tmp_map.op_arrow().op_arrow()),
                (*this).isolate_,
            );
            if old_details.kind() == property_kind::kAccessor
                && !EqualImmutableValues(
                    Self::GetValue(this, i),
                    DescriptorArray::GetStrongValue(tmp_descriptors.op_arrow().op_arrow().op_arrow(), i),
                )
            {
                return Self::Normalize(this, c"Normalize_Incompatible".as_ptr());
            }
            (*this).target_map_ = tmp_map;
            InternalIndex::op_inc(&raw mut begin_2);
        }
        (*this).state_ = Self::kAtTargetMap;
        (*this).state_
    }

    pub unsafe fn BuildDescriptorArray(this: *mut Self) -> DirectHandle_DescriptorArray {
        let instance_type = Map::instance_type((*this).old_map_.op_arrow().op_arrow().op_arrow());
        let target_nof = Map::NumberOfOwnDescriptors((*this).target_map_.op_arrow().op_arrow());
        let target_descriptors = DirectHandle_DescriptorArray::new(
            Map::instance_descriptors((*this).target_map_.op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let in_object_field_count = Map::GetInObjectProperties((*this).target_map_.op_arrow().op_arrow());
        let target_in_object_start =
            Map::GetInObjectPropertiesStartInWords((*this).target_map_.op_arrow().op_arrow()) as i32;
        // Allocate a new descriptor array large enough to hold the required
        // descriptors, with minimally the exact same size as the old descriptor
        // array.
        let new_slack: i32 = (*max_i32(
            &raw const (*this).old_nof_,
            &(DescriptorArray::number_of_descriptors((*this).old_descriptors_.op_arrow().op_arrow().op_arrow()) as i32),
        ))
        .wrapping_sub((*this).old_nof_);
        let new_descriptors = DirectHandle_DescriptorArray::new_DescriptorArray(DescriptorArray::Allocate_Isolate(
            (*this).isolate_,
            (*this).old_nof_,
            new_slack,
            allocation_type::kYoung,
        ));
        let root_nof = Map::NumberOfOwnDescriptors((*this).root_map_.op_arrow().op_arrow());
        // Given that we passed root modification check in FindRootMap() so
        // the root descriptors are either not modified at all or already more
        // general than we requested. Take |root_nof| entries as is.
        // 0 -> |root_nof|
        let mut current_field_index: i32 = 0;
        let mut range_1 = InternalIndex_Range::new(root_nof as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let old_details = DescriptorArray::GetDetails((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), i);
            if old_details.location() == property_location::kField {
                current_field_index = current_field_index.wrapping_add(old_details.field_width_in_words());
            }
            DescriptorArray::Set_Tagged_Name(
                new_descriptors.op_arrow().op_arrow().op_arrow(),
                i,
                Self::GetKey(this, i),
                DescriptorArray::GetValue((*this).old_descriptors_.op_arrow().op_arrow().op_arrow(), i),
                old_details,
            );
            InternalIndex::op_inc(&raw mut begin_1);
        }
        // Merge "updated" old_descriptor entries with target_descriptor entries.
        // |root_nof| -> |target_nof|
        let mut range_2 = InternalIndex_Range::new_usize(root_nof as usize, target_nof as usize);
        let mut begin_2 = InternalIndex_Range::begin(&raw mut range_2);
        let end_2 = InternalIndex_Range::end(&raw mut range_2);
        while begin_2.op_ne(end_2) {
            let i = InternalIndex::op_deref(&raw mut begin_2);
            let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(Self::GetKey(this, i), (*this).isolate_);
            let old_details = Self::GetDetails(this, i);
            let target_details = DescriptorArray::GetDetails(target_descriptors.op_arrow().op_arrow().op_arrow(), i);
            let next_kind: PropertyKind = old_details.kind();
            let next_attributes: PropertyAttributes = old_details.attributes();
            let next_constness = GeneralizeConstness(old_details.constness(), target_details.constness());
            // Note: failed values equality check does not invalidate per-object
            // property constness.
            let next_location: PropertyLocation = if old_details.location() == property_location::kField
                || target_details.location() == property_location::kField
                || !EqualImmutableValues(
                    DescriptorArray::GetStrongValue(target_descriptors.op_arrow().op_arrow().op_arrow(), i),
                    Self::GetValue(this, i),
                ) {
                property_location::kField
            } else {
                property_location::kDescriptor
            };
            let mut next_representation =
                Representation::generalize(&mut old_details.representation(), target_details.representation());
            if next_location == property_location::kField {
                let old_field_type = Self::GetOrComputeFieldType(this, i, old_details.location(), next_representation);
                let target_field_type = Self::GetOrComputeFieldType_DirectHandle_DescriptorArray(
                    this,
                    target_descriptors,
                    i,
                    target_details.location(),
                    next_representation,
                );
                let mut next_field_type = GeneralizeFieldType(
                    old_details.representation(),
                    old_field_type,
                    next_representation,
                    target_field_type,
                    (*this).isolate_,
                );
                Map::GeneralizeIfCanHaveTransitionableFastElementsKind(
                    (*this).isolate_,
                    instance_type,
                    &raw mut next_representation,
                    &raw mut next_field_type,
                );
                let wrapped_type = Map::WrapFieldType(next_field_type);
                let mut d = rt::room!(Descriptor);
                Descriptor::ctor(&raw mut d);
                let is_in_object: bool = current_field_index < in_object_field_count;
                let mut offset_in_words: i32 = 0;
                if is_in_object {
                    offset_in_words = target_in_object_start.wrapping_add(current_field_index);
                } else {
                    offset_in_words =
                        PropertyArray::OffsetOfElementAt(current_field_index.wrapping_sub(in_object_field_count))
                            / kTaggedSize;
                }
                if next_kind == property_kind::kData {
                    d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
                        key,
                        {
                            let mut v_1 = rt::room!(FieldStorageLocation);
                            v_1.offset_in_words = offset_in_words as u16;
                            v_1.is_in_object = is_in_object;
                            v_1
                        },
                        next_attributes,
                        next_constness,
                        next_representation,
                        &raw const wrapped_type,
                    );
                } else {
                    FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                }
                current_field_index =
                    current_field_index.wrapping_add(Descriptor::GetDetails(&raw const d).field_width_in_words());
                DescriptorArray::Set(new_descriptors.op_arrow().op_arrow().op_arrow(), i, &raw mut d);
            } else {
                let value =
                    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::GetValue(this, i), (*this).isolate_);
                let mut d = Descriptor::AccessorConstant(key, value, next_attributes);
                DescriptorArray::Set(new_descriptors.op_arrow().op_arrow().op_arrow(), i, &raw mut d);
            }
            InternalIndex::op_inc(&raw mut begin_2);
        }
        // Take "updated" old_descriptor entries.
        // |target_nof| -> |old_nof|
        let mut range_3 = InternalIndex_Range::new_usize(target_nof as usize, (*this).old_nof_ as usize);
        let mut begin_3 = InternalIndex_Range::begin(&raw mut range_3);
        let end_3 = InternalIndex_Range::end(&raw mut range_3);
        while begin_3.op_ne(end_3) {
            let i = InternalIndex::op_deref(&raw mut begin_3);
            let old_details = Self::GetDetails(this, i);
            let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(Self::GetKey(this, i), (*this).isolate_);
            let next_kind: PropertyKind = old_details.kind();
            let next_attributes: PropertyAttributes = old_details.attributes();
            let next_constness: PropertyConstness = old_details.constness();
            let next_location: PropertyLocation = old_details.location();
            let mut next_representation: Representation = old_details.representation();
            if next_location == property_location::kField {
                let mut next_field_type =
                    Self::GetOrComputeFieldType(this, i, old_details.location(), next_representation);
                rt::check!(!(*this).is_transitionable_fast_elements_kind_ || Map::IsMostGeneralFieldType(next_representation, next_field_type.op_deref()), V8_Fatal, c"is_transitionable_fast_elements_kind_ implies Map::IsMostGeneralFieldType(next_representation, *next_field_type)");
                let wrapped_type = Map::WrapFieldType(next_field_type);
                let mut d = rt::room!(Descriptor);
                Descriptor::ctor(&raw mut d);
                let is_in_object: bool = current_field_index < in_object_field_count;
                let mut offset_in_words: i32 = 0;
                if is_in_object {
                    offset_in_words = target_in_object_start.wrapping_add(current_field_index);
                } else {
                    offset_in_words =
                        PropertyArray::OffsetOfElementAt(current_field_index.wrapping_sub(in_object_field_count))
                            / kTaggedSize;
                }
                if next_kind == property_kind::kData {
                    d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
                        key,
                        {
                            let mut v_2 = rt::room!(FieldStorageLocation);
                            v_2.offset_in_words = offset_in_words as u16;
                            v_2.is_in_object = is_in_object;
                            v_2
                        },
                        next_attributes,
                        next_constness,
                        next_representation,
                        &raw const wrapped_type,
                    );
                } else {
                    FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
                }
                current_field_index =
                    current_field_index.wrapping_add(Descriptor::GetDetails(&raw const d).field_width_in_words());
                DescriptorArray::Set(new_descriptors.op_arrow().op_arrow().op_arrow(), i, &raw mut d);
            } else {
                let value =
                    DirectHandle_Object::new_Tagged_Object_Isolate_ptr(Self::GetValue(this, i), (*this).isolate_);
                let mut d = rt::room!(Descriptor);
                Descriptor::ctor(&raw mut d);
                if next_kind == property_kind::kData {
                    d = Descriptor::DataConstant(key, value, next_attributes);
                } else {
                    d = Descriptor::AccessorConstant(key, value, next_attributes);
                }
                DescriptorArray::Set(new_descriptors.op_arrow().op_arrow().op_arrow(), i, &raw mut d);
            }
            InternalIndex::op_inc(&raw mut begin_3);
        }
        DescriptorArray::Sort(new_descriptors.op_arrow().op_arrow().op_arrow());
        new_descriptors
    }

    pub unsafe fn FindSplitMap(this: *mut Self, descriptors: DirectHandle_DescriptorArray) -> DirectHandle_Map {
        let root_nof = Map::NumberOfOwnDescriptors((*this).root_map_.op_arrow().op_arrow());
        let mut current: Tagged_Map = (*this).root_map_.op_deref();
        let mut range_1 = InternalIndex_Range::new_usize(root_nof as usize, (*this).old_nof_ as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            let name = DescriptorArray::GetKey(descriptors.op_arrow().op_arrow().op_arrow(), i);
            let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), i);
            let next = TransitionsAccessor::SearchTransition(
                &mut TransitionsAccessor::new((*this).isolate_, current, false),
                name,
                details.kind(),
                details.attributes(),
            );
            if next.base.is_null() {
                break;
            }
            let next_descriptors = Map::instance_descriptors(next.op_arrow());
            let next_details = DescriptorArray::GetDetails(next_descriptors.op_arrow(), i);
            if details.constness() != next_details.constness() {
                break;
            }
            if details.location() != next_details.location() {
                break;
            }
            if !details.representation().Equals(next_details.representation()) {
                break;
            }
            if next_details.location() == property_location::kField {
                let next_field_type = DescriptorArray::GetFieldType(next_descriptors.op_arrow(), i);
                if !FieldType::NowIs(
                    DescriptorArray::GetFieldType(descriptors.op_arrow().op_arrow().op_arrow(), i),
                    next_field_type,
                ) {
                    break;
                }
            } else if !EqualImmutableValues(
                DescriptorArray::GetStrongValue(descriptors.op_arrow().op_arrow().op_arrow(), i),
                DescriptorArray::GetStrongValue(next_descriptors.op_arrow(), i),
            ) {
                break;
            }
            current = next;
            InternalIndex::op_inc(&raw mut begin_1);
        }
        direct_handle_Map(current, (*this).isolate_)
    }

    pub unsafe fn ConstructNewMap(this: *mut Self) -> MapUpdater_State {
        let new_descriptors = Self::BuildDescriptorArray(this);
        let split_map = Self::FindSplitMap(this, new_descriptors);
        let split_nof = Map::NumberOfOwnDescriptors(split_map.op_arrow().op_arrow().op_arrow());
        if (*this).old_nof_ == split_nof {
            rt::check!((*this).has_integrity_level_transition_, V8_Fatal, c"has_integrity_level_transition_");
            (*this).state_ = Self::kAtIntegrityLevelSource;
            return (*this).state_;
        }
        let split_index = InternalIndex::new(split_nof as usize);
        let split_details = Self::GetDetails(this, split_index);
        // Invalidate a transition target at |key|.
        let maybe_transition =
            MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(TransitionsAccessor::SearchTransition_Isolate_ptr(
                (*this).isolate_,
                split_map,
                Self::GetKey(this, split_index),
                split_details.kind(),
                split_details.attributes(),
            ));
        if !maybe_transition.is_null() {
            Map::DeprecateTransitionTree(
                maybe_transition.ToHandleChecked().op_arrow().op_arrow().op_arrow(),
                (*this).isolate_,
            );
        }
        // If |maybe_transition| is not nullptr then the transition array already
        // contains entry for given descriptor. This means that the transition
        // could be inserted regardless of whether transitions array is full or not.
        if maybe_transition.is_null() && !TransitionsAccessor::CanHaveMoreTransitions((*this).isolate_, split_map) {
            return Self::Normalize(this, c"Normalize_CantHaveMoreTransitions".as_ptr());
        }
        Map::NotifyLeafMapLayoutChange((*this).old_map_.op_arrow().op_arrow().op_arrow(), (*this).isolate_);
        if (*v8_flags.p()).trace_generalization.to_bool() && (*this).modified_descriptor_.is_found() {
            let old_details = DescriptorArray::GetDetails(
                (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
                (*this).modified_descriptor_,
            );
            let new_details = DescriptorArray::GetDetails(
                new_descriptors.op_arrow().op_arrow().op_arrow(),
                (*this).modified_descriptor_,
            );
            let mut old_field_type = MaybeDirectHandle_FieldType::new();
            let mut new_field_type = MaybeDirectHandle_FieldType::new();
            let mut old_value = MaybeDirectHandle_Object::new();
            let mut new_value = MaybeDirectHandle_Object::new();
            if old_details.location() == property_location::kField {
                old_field_type = MaybeDirectHandle_FieldType::new_FieldType(direct_handle_FieldType(
                    DescriptorArray::GetFieldType(
                        (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
                        (*this).modified_descriptor_,
                    ),
                    (*this).isolate_,
                ));
            } else {
                old_value = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(direct_handle_Object(
                    DescriptorArray::GetStrongValue(
                        (*this).old_descriptors_.op_arrow().op_arrow().op_arrow(),
                        (*this).modified_descriptor_,
                    ),
                    (*this).isolate_,
                ));
            }
            if new_details.location() == property_location::kField {
                new_field_type = MaybeDirectHandle_FieldType::new_FieldType(direct_handle_FieldType(
                    DescriptorArray::GetFieldType(
                        new_descriptors.op_arrow().op_arrow().op_arrow(),
                        (*this).modified_descriptor_,
                    ),
                    (*this).isolate_,
                ));
            } else {
                new_value = MaybeDirectHandle_Object::new_Object_DirectHandle_Object(direct_handle_Object(
                    DescriptorArray::GetStrongValue(
                        new_descriptors.op_arrow().op_arrow().op_arrow(),
                        (*this).modified_descriptor_,
                    ),
                    (*this).isolate_,
                ));
            }
            PrintGeneralization(
                (*this).isolate_,
                (*this).old_map_,
                *stdout.p(),
                rt::EMPTY.as_ptr(),
                (*this).modified_descriptor_,
                split_nof,
                (*this).old_nof_,
                old_details.location() == property_location::kDescriptor
                    && (*this).new_location_ == property_location::kField,
                old_details.representation(),
                new_details.representation(),
                old_details.constness(),
                new_details.constness(),
                old_field_type,
                old_value,
                new_field_type,
                new_value,
            );
        }
        let new_map = Map::AddMissingTransitions((*this).isolate_, split_map, new_descriptors);
        let had_any_enum_cache: bool = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*EnumCache::keys(
                DescriptorArray::enum_cache(
                    Map::instance_descriptors(split_map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )
                .op_arrow(),
            )
            .op_arrow())
            .base
            .base,
        )) > 0
            || *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*EnumCache::keys(
                    DescriptorArray::enum_cache((*this).old_descriptors_.op_arrow().op_arrow().op_arrow()).op_arrow(),
                )
                .op_arrow())
                .base
                .base,
            )) > 0;
        // Deprecated part of the transition tree is no longer reachable, so replace
        // current instance descriptors in the "survived" part of the tree with
        // the new descriptors to maintain descriptors sharing invariant.
        Map::ReplaceDescriptors(
            split_map.op_arrow().op_arrow().op_arrow(),
            (*this).isolate_,
            new_descriptors.op_deref(),
        );
        // If the old descriptors had an enum cache (or if {split_map}'s descriptors
        // had one), make sure the new ones do too.
        if had_any_enum_cache && Map::NumberOfEnumerableProperties(new_map.op_arrow().op_arrow()) > 0 {
            FastKeyAccumulator::InitializeFastPropertyEnumCache(
                (*this).isolate_,
                DirectHandle_Map::new_Map(new_map),
                Map::NumberOfEnumerableProperties(new_map.op_arrow().op_arrow()),
                allocation_type::kOld,
            );
        }
        if (*this).has_integrity_level_transition_ {
            (*this).target_map_ = new_map;
            (*this).state_ = Self::kAtIntegrityLevelSource;
        } else {
            (*this).result_map_ = new_map;
            (*this).state_ = Self::kEnd;
        }
        (*this).state_
    }

    pub unsafe fn ConstructNewMapWithIntegrityLevelTransition(this: *mut Self) -> MapUpdater_State {
        if !TransitionsAccessor::CanHaveMoreTransitions(
            (*this).isolate_,
            DirectHandle_Map::new_Map((*this).target_map_),
        ) {
            return Self::Normalize(this, c"Normalize_CantHaveMoreTransitions".as_ptr());
        }
        (*this).result_map_ = Map::CopyForPreventExtensions(
            (*this).isolate_,
            DirectHandle_Map::new_Map((*this).target_map_),
            (*this).integrity_level_,
            (*this).integrity_level_symbol_,
            c"CopyForPreventExtensions".as_ptr(),
            Map::elements_kind((*this).old_map_.op_arrow().op_arrow().op_arrow()) == DICTIONARY_ELEMENTS,
        );
        (*this).state_ = Self::kEnd;
        (*this).state_
    }
}

pub unsafe fn PrintReconfiguration(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    file: *mut _IO_FILE,
    modify_index: InternalIndex,
    kind: PropertyKind,
    attributes: PropertyAttributes,
) {
    rt::large!(os, OFStream);
    OFStream::ctor(os, file);
    let _os = rt::guard(os);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"[reconfiguring]".as_ptr());
    let name = DescriptorArray::GetKey(
        Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
        modify_index,
    );
    if IsString_Tagged_HeapObject(name.base) {
        String_::PrintOn__IO_FILE_ptr(
            Cast_String__Name_Tagged(name, SourceLocation::CurrentIfDebug()).op_arrow(),
            file,
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"{symbol ".as_ptr()),
                name.base.base.ptr() as *mut rt::c_void,
            ),
            c"}".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c": ".as_ptr()),
            if kind == property_kind::kData { c"kData".as_ptr() } else { c"ACCESSORS".as_ptr() },
        ),
        c", attrs: ".as_ptr(),
    );
    op_shl_char_traits_i8_i8_ptr(
        op_shl_PropertyAttributes_ref(os as *mut ostream, &raw const attributes),
        c" [".as_ptr(),
    );
    JavaScriptFrame::PrintTop(isolate, file, false, true);
    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"]\n".as_ptr());
}

impl MapUpdater {
    // static
    pub unsafe fn ReconfigureExistingProperty(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptor: InternalIndex,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
    ) -> Handle_Map {
        if !IsMap_Tagged_HeapObject(Map::GetBackPointer(map.op_arrow().op_arrow().op_arrow())) {
            // There is no benefit from reconstructing transition tree for maps without
            // back pointers, normalize and try to hit the map cache instead.
            return Map::Normalize(
                isolate,
                map,
                CLEAR_INOBJECT_PROPERTIES,
                c"Normalize_AttributesMismatchProtoMap".as_ptr(),
            );
        }
        if (*v8_flags.p()).trace_generalization.to_bool() {
            PrintReconfiguration(isolate, map, *stdout.p(), descriptor, kind, attributes);
        }
        {
            rt::large!(t_1, Self);
            Self::ctor(t_1, isolate, map);
            Self::ReconfigureToDataField(
                t_1,
                descriptor,
                attributes,
                constness,
                Representation::None_(),
                FieldType::None__Isolate_ptr(isolate),
            )
        }
    }

    // static
    pub unsafe fn UpdateFieldType(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        descriptor: InternalIndex,
        name: DirectHandle_Name,
        new_constness: PropertyConstness,
        mut new_representation: Representation,
        new_type: DirectHandle_FieldType,
    ) {
        rt::check!(
            AllowJSObjectModification::IsAllowed(isolate),
            V8_Fatal,
            c"AllowJSObjectModification::IsAllowed(isolate)"
        );
        // We store raw pointers in the queue, so no allocations are allowed.
        let mut no_gc = DisallowGarbageCollection::new();
        let mut details = DescriptorArray::GetDetails(
            Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
            descriptor,
        );
        if details.location() != property_location::kField {
            return;
        }
        let _cmp = CmpEQImpl_PropertyKind_PropertyKind(property_kind::kData, details.kind());
        rt::check!(_cmp, V8_Fatal, c"PropertyKind::kData == details.kind()");
        if new_constness != details.constness() && Map::is_prototype_map(map.op_arrow().op_arrow().op_arrow()) {
            JSObject::InvalidatePrototypeChains(map.op_deref());
        }
        // Use SmallVector with an index cursor for BFS traversal instead of
        // std::queue (backed by std::deque) to avoid a 4 KiB heap allocation for
        // typical transition trees.
        rt::large!(backlog, SmallVector_Tagged_Map_64);
        SmallVector_Tagged_Map_64::ctor(backlog);
        let _backlog = rt::guard(backlog);
        SmallVector_Tagged_Map_64::push_back(backlog, map.op_deref());
        rt::large!(sidestep_transition, SmallVector_Tagged_Map_16);
        SmallVector_Tagged_Map_16::ctor(sidestep_transition);
        let _sidestep_transition = rt::guard(sidestep_transition);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut i: usize = 0;
        while i < SmallVector_Tagged_Map_64::size(backlog) {
            let current = *SmallVector_Tagged_Map_64::op_index(backlog, i);
            i = i.wrapping_add(1);
            let mut transitions = TransitionsAccessor::new(isolate, current, false);
            TransitionsAccessor::ForEachTransition_Lambda_Lambda(
                &raw mut transitions,
                &raw mut no_gc,
                MapUpdater_UpdateFieldType_Lambda_1297 { backlog },
                MapUpdater_UpdateFieldType_Lambda_1298 { sidestep_transition },
            );
            let descriptors = Map::instance_descriptors(current.op_arrow());
            details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor);
            rt::check!(details.representation().Equals(new_representation) || details.representation().CanBeInPlaceChangedTo(new_representation), V8_Fatal, c"details.representation().Equals(new_representation) || details.representation().CanBeInPlaceChangedTo(new_representation)");
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if new_constness == details.constness()
                && new_representation.Equals(details.representation())
                && FieldType::Equals(
                    DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor),
                    new_type.op_deref(),
                )
            {
                continue;
            }
            let wrapped_type = Map::WrapFieldType(new_type);
            let mut d = Descriptor::DataField_DirectHandle_Name_FieldStorageLocation_Property(
                name,
                details.storage_location(),
                details.attributes(),
                new_constness,
                new_representation,
                &raw const wrapped_type,
            );
            DescriptorArray::Replace(descriptors.op_arrow(), descriptor, &raw mut d);
        }
        for current in rt::values(
            SmallVector_Tagged_Map_16::begin(sidestep_transition),
            SmallVector_Tagged_Map_16::end(sidestep_transition),
        ) {
            let descriptors = Map::instance_descriptors(current.op_arrow());
            details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor);
            // Through side-steps we can reach transition trees which are already more
            // generalized. Ensure we don't re-concretize them.
            let cur_new_constness = GeneralizeConstness(new_constness, details.constness());
            let cur_new_representation =
                Representation::generalize(&raw mut new_representation, details.representation());
            let cur_new_type = GeneralizeFieldType(
                details.representation(),
                direct_handle_FieldType(DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor), isolate),
                cur_new_representation,
                new_type,
                isolate,
            );
            rt::check!(
                Representation::fits_into(&raw const new_representation, cur_new_representation),
                V8_Fatal,
                c"new_representation.fits_into(cur_new_representation)"
            );
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if cur_new_constness != details.constness()
                || !cur_new_representation.Equals(details.representation())
                || !FieldType::Equals(
                    DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor),
                    cur_new_type.op_deref(),
                )
            {
                Self::GeneralizeField_Isolate_ptr(
                    isolate,
                    direct_handle_Map(current, isolate),
                    descriptor,
                    cur_new_constness,
                    cur_new_representation,
                    cur_new_type,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater_UpdateFieldType_Lambda_1297 {
    pub backlog: *mut SmallVector_Tagged_Map_64,
}

impl MapUpdater_UpdateFieldType_Lambda_1297 {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_Map) {
        SmallVector_Tagged_Map_64::push_back((*this).backlog, target);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater_UpdateFieldType_Lambda_1298 {
    pub sidestep_transition: *mut SmallVector_Tagged_Map_16,
}

impl MapUpdater_UpdateFieldType_Lambda_1298 {
    #[inline]
    pub unsafe fn call(this: *const Self, target: Tagged_Object) {
        if !target.base.IsSmi()
            && !Map::is_deprecated(Cast_Map_Object_Tagged(target, SourceLocation::CurrentIfDebug()).op_arrow())
        {
            SmallVector_Tagged_Map_16::push_back(
                (*this).sidestep_transition,
                Cast_Map_Object_Tagged(target, SourceLocation::CurrentIfDebug()),
            );
        }
    }
}

impl MapUpdater {
    // TODO(jgruber): Lock the map-updater mutex.
    // static
    pub unsafe fn GeneralizeField_Isolate_ptr(
        isolate: *mut Isolate,
        map: DirectHandle_Map,
        modify_index: InternalIndex,
        mut new_constness: PropertyConstness,
        new_representation: Representation,
        mut new_field_type: DirectHandle_FieldType,
    ) {
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        // Check if we actually need to generalize the field type at all.
        let old_descriptors =
            DirectHandle_DescriptorArray::new(Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()), isolate);
        let old_details = DescriptorArray::GetDetails(old_descriptors.op_arrow().op_arrow().op_arrow(), modify_index);
        let old_constness: PropertyConstness = old_details.constness();
        let old_representation: Representation = old_details.representation();
        let old_field_type = DirectHandle_FieldType::new_Tagged_FieldType(
            DescriptorArray::GetFieldType(old_descriptors.op_arrow().op_arrow().op_arrow(), modify_index),
            isolate,
        );
        rt::check!(
            !IsClass(old_field_type.op_deref()) || old_representation.IsHeapObject(),
            V8_Fatal,
            c"IsClass(*old_field_type) implies old_representation.IsHeapObject()"
        );
        // Return if the current map is general enough to hold requested constness and
        // representation/field type.
        if IsGeneralizableTo_PropertyConstness(new_constness, old_constness)
            && old_representation.Equals(new_representation)
            && FieldType::NowIs_DirectHandle_FieldType(new_field_type.op_deref(), old_field_type)
        {
            return;
        }
        // Determine the field owner.
        let field_owner = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            Map::FindFieldOwner(map.op_arrow().op_arrow().op_arrow(), modify_index),
            isolate,
        );
        let descriptors = DirectHandle_DescriptorArray::new(
            Map::instance_descriptors(field_owner.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
        new_field_type =
            GeneralizeFieldType(old_representation, old_field_type, new_representation, new_field_type, isolate);
        new_constness = GeneralizeConstness(old_constness, new_constness);
        let details = DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), modify_index);
        let name = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
            DescriptorArray::GetKey(descriptors.op_arrow().op_arrow().op_arrow(), modify_index),
            isolate,
        );
        Self::UpdateFieldType(
            isolate,
            field_owner,
            modify_index,
            name,
            new_constness,
            new_representation,
            new_field_type,
        );
        let mut dep_groups = Flags_DependencyGroup_u32::new();
        if new_constness != old_constness {
            Flags_DependencyGroup_u32::op_or_assign(&raw mut dep_groups, DependentCode::kFieldConstGroup);
        }
        if !FieldType::Equals(new_field_type.op_deref(), old_field_type.op_deref()) {
            Flags_DependencyGroup_u32::op_or_assign(&raw mut dep_groups, DependentCode::kFieldTypeGroup);
        }
        if !new_representation.Equals(old_representation) {
            Flags_DependencyGroup_u32::op_or_assign(&raw mut dep_groups, DependentCode::kFieldRepresentationGroup);
        }
        DependentCode::DeoptimizeDependencyGroups_Map(isolate, field_owner.op_deref(), dep_groups);
        if (*v8_flags.p()).trace_generalization.to_bool() {
            PrintGeneralization(
                isolate,
                map,
                *stdout.p(),
                c"field type generalization".as_ptr(),
                modify_index,
                Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
                Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
                false,
                details.representation(),
                DescriptorArray::GetDetails(descriptors.op_arrow().op_arrow().op_arrow(), modify_index)
                    .representation(),
                old_constness,
                new_constness,
                MaybeDirectHandle_FieldType::new_FieldType(old_field_type),
                MaybeDirectHandle_Object::new(),
                MaybeDirectHandle_FieldType::new_FieldType(new_field_type),
                MaybeDirectHandle_Object::new(),
            );
        }
    }
}

// The |MapUpdater| class implements all sorts of map reconfigurations
// including changes of elements kind, property attributes, property kind,
// property location and field representations/type changes. It ensures that
// the reconfigured map and all the intermediate maps are properly integrated
// into the existing transition tree.
//
// To avoid high degrees over polymorphism, and to stabilize quickly, on every
// rewrite the new type is deduced by merging the current type with any
// potential new (partial) version of the type in the transition tree.
// To do this, on each rewrite:
// - Search the root of the transition tree using FindRootMap, remember
//   the integrity level (preventExtensions/seal/freeze) of transitions.
// - Find/create a |root_map| with the requested |new_elements_kind|.
// - Find |target_map|, the newest matching version of this map using the
//   "updated" |old_map|'s descriptor array (i.e. whose entry at |modify_index|
//   is considered to be of |new_kind| and having |new_attributes|) to walk
//   the transition tree. If there was an integrity level transition on the path
//   to the old map, use the descriptor array of the map preceding the first
//   integrity level transition (|integrity_source_map|), and try to replay
//   the integrity level transition afterwards.
// - Merge/generalize the "updated" descriptor array of the |old_map| and
//   descriptor array of the |target_map|.
// - Generalize the |modify_index| descriptor using |new_representation| and
//   |new_field_type|.
// - Walk the tree again starting from the root towards |target_map|. Stop at
//   |split_map|, the first map whose descriptor array does not match the merged
//   descriptor array.
// - If |target_map| == |split_map|, and there are no integrity level
//   transitions, |target_map| is in the expected state. Return it.
// - Otherwise, invalidate the outdated transition target from |target_map|, and
//   replace its transition tree with a new branch for the updated descriptors.
// - If the |old_map| had integrity level transition, create the new map for it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater {
    pub isolate_: *mut Isolate,
    pub old_map_: DirectHandle_Map,
    pub old_descriptors_: DirectHandle_DescriptorArray,
    pub root_map_: Handle_Map,
    pub target_map_: Handle_Map,
    pub result_map_: Handle_Map,
    pub old_nof_: i32,
    // Information about integrity level transitions.
    pub has_integrity_level_transition_: bool,
    pub integrity_level_: PropertyAttributes,
    pub integrity_level_symbol_: DirectHandle_Symbol,
    pub integrity_source_map_: DirectHandle_Map,
    pub state_: MapUpdater_State,
    pub new_elements_kind_: ElementsKind,
    pub new_instance_type_: InstanceType,
    pub is_transitionable_fast_elements_kind_: bool,
    pub new_prototype_: DirectHandle_JSPrototype,
    // If |modified_descriptor_.is_found()|, then the fields below form
    // an "update" of the |old_map_|'s descriptors.
    pub modified_descriptor_: InternalIndex,
    pub new_kind_: PropertyKind,
    pub new_attributes_: PropertyAttributes,
    pub new_constness_: PropertyConstness,
    pub new_location_: PropertyLocation,
    pub new_representation_: Representation,
    // Data specific to kField location.
    pub new_field_type_: DirectHandle_FieldType,
}

// Change instance type.
pub type MapUpdater_InstanceTypeChange = i32;
pub mod map_updater_instance_type_change {
    pub const kTypedArrayDetaching: i32 = 0;
}

pub type MapUpdater_State = u32;
impl MapUpdater {
    pub const kInitialized: MapUpdater_State = 0;
    pub const kAtRootMap: MapUpdater_State = 1;
    pub const kAtTargetMap: MapUpdater_State = 2;
    pub const kAtIntegrityLevelSource: MapUpdater_State = 3;
    pub const kEnd: MapUpdater_State = 4;
}
