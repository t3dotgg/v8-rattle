// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-updater.cc, src/objects/map-updater.h

use std::ptr;
use crate::instance_types;
use crate::imports::stdout;
use crate::lib::algorithm::max;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::optional;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::type_traits::CallWithArgs;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_implies, cmp_eq_impl_11, unimplemented, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowGarbageCollection};
use crate::src::common::globals::{AllocationType, ConcurrencyMode, RELEASE_STORE, TAGGED_SIZE, is_concurrent};
use crate::src::copies::base::logging::{cmp_eq_impl_map_updater_state, cmp_eq_impl_property_kind};
use crate::src::copies::base::small_vector::{INLINE_SIZE_16, INLINE_SIZE_64};
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, handle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::objects::casting::cast;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::{DescriptorArray, EnumCache};
use crate::src::objects::elements_kind::{
    ElementsKind, is_more_general_elements_kind_transition, is_transitionable_fast_elements_kind,
};
use crate::src::objects::field_type::{FieldType, is_class};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{HeapObject, is_map_heap_object, is_string_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::keys::FastKeyAccumulator;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::objects::{Brief, Object, PropertyNormalizationMode, print_brief};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::property::{Descriptor, print_property_attributes, print_property_constness};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{
    FROZEN, FieldStorageLocation, NONE, PropertyAttributes, PropertyConstness, PropertyDetails, PropertyKind,
    PropertyLocation, READ_ONLY, Representation, SEALED, generalize_constness, is_generalizable_to,
    is_generalizable_to_property_constness,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::JSPrototype;
use crate::src::utils::ostreams::OFStream;
#[cfg(feature = "dchecks")]
use crate::{
    src::objects::elements_kind::is_any_nonextensible_elements_kind,
    src::objects::elements_kind::is_typed_array_or_rab_gsab_typed_array_elements_kind,
    src::objects::instance_type::is_js_object_map,
};

/// The |MapUpdater| class implements all sorts of map reconfigurations
/// including changes of elements kind, property attributes, property kind,
/// property location and field representations/type changes. It ensures that
/// the reconfigured map and all the intermediate maps are properly integrated
/// into the existing transition tree.
///
/// To avoid high degrees over polymorphism, and to stabilize quickly, on every
/// rewrite the new type is deduced by merging the current type with any
/// potential new (partial) version of the type in the transition tree.
/// To do this, on each rewrite:
/// - Search the root of the transition tree using find_root_map, remember
///   the integrity level (preventExtensions/seal/freeze) of transitions.
/// - Find/create a |root_map| with the requested |new_elements_kind|.
/// - Find |target_map|, the newest matching version of this map using the
///   "updated" |old_map|'s descriptor array (i.e. whose entry at |modify_index|
///   is considered to be of |new_kind| and having |new_attributes|) to walk
///   the transition tree. If there was an integrity level transition on the path
///   to the old map, use the descriptor array of the map preceding the first
///   integrity level transition (|integrity_source_map|), and try to replay
///   the integrity level transition afterwards.
/// - Merge/generalize the "updated" descriptor array of the |old_map| and
///   descriptor array of the |target_map|.
/// - Generalize the |modify_index| descriptor using |new_representation| and
///   |new_field_type|.
/// - Walk the tree again starting from the root towards |target_map|. Stop at
///   |split_map|, the first map whose descriptor array does not match the merged
///   descriptor array.
/// - If |target_map| == |split_map|, and there are no integrity level
///   transitions, |target_map| is in the expected state. Return it.
/// - Otherwise, invalidate the outdated transition target from |target_map|, and
///   replace its transition tree with a new branch for the updated descriptors.
/// - If the |old_map| had integrity level transition, create the new map for it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdater {
    pub isolate: *mut Isolate,
    pub old_map: DirectHandle<Map>,
    pub old_descriptors: DirectHandle<DescriptorArray>,
    pub root_map: Handle<Map>,
    pub target_map: Handle<Map>,
    pub result_map: Handle<Map>,
    pub old_nof: i32,
    /// Information about integrity level transitions.
    pub has_integrity_level_transition: bool,
    pub integrity_level: PropertyAttributes,
    pub integrity_level_symbol: DirectHandle<Symbol>,
    pub integrity_source_map: DirectHandle<Map>,
    pub state: MapUpdaterState,
    pub new_elements_kind: ElementsKind,
    pub new_instance_type: InstanceType,
    pub is_transitionable_fast_elements_kind: bool,
    pub new_prototype: DirectHandle<JSPrototype>,
    /// If |modified_descriptor.is_found()|, then the fields below form
    /// an "update" of the |old_map|'s descriptors.
    pub modified_descriptor: InternalIndex,
    pub new_kind: PropertyKind,
    pub new_attributes: PropertyAttributes,
    pub new_constness: PropertyConstness,
    pub new_location: PropertyLocation,
    pub new_representation: Representation,
    /// Data specific to kField location.
    pub new_field_type: DirectHandle<FieldType>,
}

/// Change instance type.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InstanceTypeChange {
    TypedArrayDetaching,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MapUpdaterState {
    Initialized,
    AtRootMap,
    AtTargetMap,
    AtIntegrityLevelSource,
    End,
}

#[inline]
pub unsafe fn equal_immutable_values(obj1: TaggedObject, obj2: TaggedObject) -> bool {
    if obj1.base.eq(obj2.base) {
        // Valid for both Data and Accessor kinds.
        return true;
    }
    // TODO(ishell): compare AccessorPairs.
    false
}

pub unsafe fn generalize_field_type(
    rep1: Representation,
    type1: DirectHandle<FieldType>,
    rep2: Representation,
    type2: DirectHandle<FieldType>,
    isolate: *mut Isolate,
) -> DirectHandle<FieldType> {
    if FieldType::now_is_direct_handle(type1.deref_field_type(), type2) {
        return type2;
    }
    if FieldType::now_is_direct_handle(type2.deref_field_type(), type1) {
        return type1;
    }
    FieldType::any_with_isolate(isolate)
}

pub unsafe fn print_generalization(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    file: *mut IOFILE,
    reason: *const i8,
    modify_index: InternalIndex,
    split: i32,
    descriptors: i32,
    descriptor_to_field: bool,
    old_representation: Representation,
    new_representation: Representation,
    old_constness: PropertyConstness,
    new_constness: PropertyConstness,
    old_field_type: MaybeDirectHandle<FieldType>,
    old_value: MaybeDirectHandle<Object>,
    new_field_type: MaybeDirectHandle<FieldType>,
    new_value: MaybeDirectHandle<Object>,
) {
    rt::object!(os = OFStream::construct(file));
    print_str(os as *mut ostream, c"[generalizing]".as_ptr());
    let name = DescriptorArray::get_key(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), modify_index);
    if is_string_heap_object(name.base) {
        String::print_on(cast::<String, Name, _, Tagged<String>>(name).arrow(), file);
    } else {
        print_str(
            ostream::shl_void(
                print_str(os as *mut ostream, c"{symbol ".as_ptr()),
                name.base.base.ptr() as *mut rt::c_void,
            ),
            c"}".as_ptr(),
        );
    }
    print_str(os as *mut ostream, c":".as_ptr());
    if descriptor_to_field {
        print_str(os as *mut ostream, c"c".as_ptr());
    } else {
        print_str(print_str(os as *mut ostream, old_representation.mnemonic()), c"{".as_ptr());
        if old_field_type.is_null() {
            print_brief(os as *mut ostream, &Brief::new(old_value.to_handle_checked().deref_object().base));
        } else {
            FieldType::print_to(old_field_type.to_handle_checked().deref_field_type(), os as *mut ostream);
        }
        print_str(print_property_constness(print_str(os as *mut ostream, c";".as_ptr()), old_constness), c"}".as_ptr());
    }
    print_str(print_str(print_str(os as *mut ostream, c"->".as_ptr()), new_representation.mnemonic()), c"{".as_ptr());
    if new_field_type.is_null() {
        print_brief(os as *mut ostream, &Brief::new(new_value.to_handle_checked().deref_object().base));
    } else {
        FieldType::print_to(new_field_type.to_handle_checked().deref_field_type(), os as *mut ostream);
    }
    print_str(print_property_constness(print_str(os as *mut ostream, c";".as_ptr()), new_constness), c"} (".as_ptr());
    if rt::strlen(reason) > 0 {
        print_str(os as *mut ostream, reason);
    } else {
        print_str(
            ostream::shl_i32(print_str(os as *mut ostream, c"+".as_ptr()), descriptors.wrapping_sub(split)),
            c" maps".as_ptr(),
        );
    }
    print_str(os as *mut ostream, c") [".as_ptr());
    JavaScriptFrame::print_top(isolate, file, false, true);
    print_str(os as *mut ostream, c"]\n".as_ptr());
}

impl MapUpdater {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, old_map: DirectHandle<Map>) {
        (*this).isolate = isolate;
        (*this).old_map = old_map;
        (*this).old_descriptors =
            DirectHandle::with_object(Map::instance_descriptors(old_map.arrow().arrow().arrow()), (*this).isolate);
        (*this).root_map = Handle::new();
        (*this).target_map = Handle::new();
        (*this).result_map = Handle::new();
        (*this).old_nof = Map::number_of_own_descriptors((*this).old_map.arrow().arrow().arrow());
        (*this).has_integrity_level_transition = false;
        (*this).integrity_level = NONE;
        (*this).integrity_level_symbol = DirectHandle::new();
        (*this).integrity_source_map = DirectHandle::new();
        (*this).state = MapUpdaterState::Initialized;
        (*this).new_elements_kind = Map::elements_kind((*this).old_map.arrow().arrow().arrow());
        (*this).new_instance_type = Map::instance_type((*this).old_map.arrow().arrow().arrow());
        (*this).is_transitionable_fast_elements_kind = is_transitionable_fast_elements_kind((*this).new_elements_kind);
        (*this).new_prototype = DirectHandle::new();
        (*this).modified_descriptor = InternalIndex::not_found();
        (*this).new_kind = PropertyKind::Data;
        (*this).new_attributes = NONE;
        (*this).new_constness = PropertyConstness::Mutable;
        (*this).new_location = PropertyLocation::Field;
        (*this).new_representation = Representation::none();
        (*this).new_field_type = DirectHandle::new();
        // We shouldn't try to update remote objects.
        // DCHECK(!is_function_template_info(old_map->find_root_map()->get_constructor()));
    }

    /// Returns name of a |descriptor| property.
    #[inline]
    pub unsafe fn get_key(this: *const Self, descriptor: InternalIndex) -> Tagged<Name> {
        DescriptorArray::get_key((*this).old_descriptors.arrow().arrow().arrow(), descriptor)
    }

    /// Returns property details of a |descriptor| in "updated" |old_descriptors|
    /// array.
    #[inline]
    pub unsafe fn get_details(this: *const Self, descriptor: InternalIndex) -> PropertyDetails {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq((*this).modified_descriptor) {
            let mut attributes = (*this).new_attributes;
            // If the original map was sealed or frozen, let's use the old
            // attributes so that we follow the same transition path as before.
            // Note that the user could not have changed the attributes because
            // both seal and freeze make the properties non-configurable. An exception
            // is transitioning from [[Writable]] = true to [[Writable]] = false (this
            // is allowed for frozen and sealed objects). To support it, we use the new
            // attributes if they have [[Writable]] == false.
            if ((*this).integrity_level == SEALED || (*this).integrity_level == FROZEN)
                && ((*this).new_attributes & READ_ONLY) as i32 == 0
            {
                attributes = DescriptorArray::get_details((*this).old_descriptors.arrow().arrow().arrow(), descriptor)
                    .attributes();
            }
            return PropertyDetails::with_kind_and_location(
                (*this).new_kind,
                attributes,
                (*this).new_location,
                (*this).new_constness,
                (*this).new_representation,
            );
        }
        DescriptorArray::get_details((*this).old_descriptors.arrow().arrow().arrow(), descriptor)
    }

    /// Returns value of a |descriptor| with kDescriptor location in "updated"
    /// |old_descriptors| array.
    #[inline]
    pub unsafe fn get_value(this: *const Self, descriptor: InternalIndex) -> TaggedObject {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq((*this).modified_descriptor) {
            rt::dcheck!(matches!((*this).new_location, PropertyLocation::Descriptor));
            return TaggedObject::new();
        }
        rt::dcheck!(matches!(Self::get_details(this, descriptor).location(), PropertyLocation::Descriptor));
        DescriptorArray::get_strong_value((*this).old_descriptors.arrow().arrow().arrow(), descriptor)
    }

    /// Returns field type for a |descriptor| with kField location in "updated"
    /// |old_descriptors| array.
    #[inline]
    pub unsafe fn get_field_type(this: *const Self, descriptor: InternalIndex) -> Tagged<FieldType, TaggedObject> {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq((*this).modified_descriptor) {
            rt::dcheck!(matches!((*this).new_location, PropertyLocation::Field));
            return (*this).new_field_type.deref_field_type();
        }
        rt::dcheck!(matches!(Self::get_details(this, descriptor).location(), PropertyLocation::Field));
        DescriptorArray::get_field_type((*this).old_descriptors.arrow().arrow().arrow(), descriptor)
    }

    /// If a |descriptor| property in "updated" |old_descriptors| has kField
    /// location then returns its field type, otherwise computes the optimal field
    /// type for the descriptor's value and |representation|. The |location|
    /// value must be a pre-fetched location for |descriptor|.
    #[inline]
    pub unsafe fn get_or_compute_field_type(
        this: *const Self,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        rt::dcheck!(descriptor.is_found());
        // |location| is just a pre-fetched get_details(descriptor).location().
        rt::dcheck!(location == Self::get_details(this, descriptor).location());
        if matches!(location, PropertyLocation::Field) {
            direct_handle_tagged::<FieldType, Tagged<FieldType, TaggedObject>>(
                Self::get_field_type(this, descriptor),
                (*this).isolate,
            )
        } else {
            Object::optimal_type(Self::get_value(this, descriptor), (*this).isolate, representation)
        }
    }

    /// If a |descriptor| property in given |descriptors| array has kField
    /// location then returns its field type, otherwise computes the optimal field
    /// type for the descriptor's value and |representation|.
    /// The |location| value must be a pre-fetched location for |descriptor|.
    #[inline]
    pub unsafe fn get_or_compute_field_type_descriptor_array(
        this: *mut Self,
        descriptors: DirectHandle<DescriptorArray>,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        // |location| is just a pre-fetched get_details(descriptor).location().
        // DCHECK_EQ(descriptors->get_details(descriptor).location(), location);
        if matches!(location, PropertyLocation::Field) {
            direct_handle_tagged::<FieldType, Tagged<FieldType, TaggedObject>>(
                DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), descriptor),
                (*this).isolate,
            )
        } else {
            Object::optimal_type(
                DescriptorArray::get_strong_value(descriptors.arrow().arrow().arrow(), descriptor),
                (*this).isolate,
                representation,
            )
        }
    }

    /// Prepares for reconfiguring of a property at |descriptor| to data field
    /// with given |attributes| and |representation|/|field_type| and
    /// performs the steps 1-6.
    pub unsafe fn reconfigure_to_data_field(
        this: *mut Self,
        descriptor: InternalIndex,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        mut representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) -> Handle<Map> {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        rt::dcheck!(descriptor.is_found());
        // DCHECK(!old_map->is_dictionary_map());
        rt::object!(
            mutex_guard = ParkedMutexGuardIf::construct(
                Isolate::main_thread_local_isolate((*this).isolate),
                Isolate::map_updater_access((*this).isolate),
                true
            )
        );
        (*this).modified_descriptor = descriptor;
        (*this).new_kind = PropertyKind::Data;
        (*this).new_attributes = attributes;
        (*this).new_location = PropertyLocation::Field;
        let old_details =
            DescriptorArray::get_details((*this).old_descriptors.arrow().arrow().arrow(), (*this).modified_descriptor);
        // If property kind is not reconfigured merge the result with
        // representation/field type from the old descriptor.
        if old_details.kind() == (*this).new_kind {
            (*this).new_constness = generalize_constness(constness, old_details.constness());
            let old_representation = old_details.representation();
            (*this).new_representation = Representation::generalize(&raw mut representation, old_representation);
            let old_field_type = Self::get_or_compute_field_type_descriptor_array(
                this,
                (*this).old_descriptors,
                (*this).modified_descriptor,
                old_details.location(),
                (*this).new_representation,
            );
            (*this).new_field_type = generalize_field_type(
                old_representation,
                old_field_type,
                (*this).new_representation,
                field_type,
                (*this).isolate,
            );
        } else {
            // We don't know if this is a first property kind reconfiguration
            // and we don't know which value was in this property previously
            // therefore we can't treat such a property as constant.
            (*this).new_constness = PropertyConstness::Mutable;
            (*this).new_representation = representation;
            (*this).new_field_type = field_type;
        }
        Map::generalize_if_can_have_transitionable_fast_elements_kind(
            (*this).isolate,
            Map::instance_type((*this).old_map.arrow().arrow().arrow()),
            &raw mut (*this).new_representation,
            &raw mut (*this).new_field_type,
        );
        if matches!(Self::try_reconfigure_to_data_field_inplace(this), MapUpdaterState::End) {
            return (*this).result_map;
        }
        if matches!(Self::find_root_map(this), MapUpdaterState::End) {
            return (*this).result_map;
        }
        if matches!(Self::find_target_map(this), MapUpdaterState::End) {
            return (*this).result_map;
        }
        if matches!(Self::construct_new_map(this), MapUpdaterState::AtIntegrityLevelSource) {
            Self::construct_new_map_with_integrity_level_transition(this);
        }
        let _cmp = cmp_eq_impl_map_updater_state(MapUpdaterState::End, (*this).state);
        rt::check!(_cmp, v8_fatal, c"kEnd == state_");
        (*this).result_map
    }

    /// Prepares for reconfiguring elements kind and performs the steps 1-6.
    pub unsafe fn reconfigure_elements_kind(this: *mut Self, elements_kind: ElementsKind) -> DirectHandle<Map> {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        (*this).new_elements_kind = elements_kind;
        (*this).is_transitionable_fast_elements_kind = is_transitionable_fast_elements_kind((*this).new_elements_kind);
        DirectHandle::from_handle(Self::update(this))
    }

    pub unsafe fn change_instance_type(this: *mut Self, instance_type_change: InstanceTypeChange) -> DirectHandle<Map> {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        match instance_type_change {
            InstanceTypeChange::TypedArrayDetaching => {
                let _cmp = cmp_eq_impl_11(
                    Map::instance_type((*this).old_map.arrow().arrow().arrow()),
                    instance_types::JS_TYPED_ARRAY_TYPE,
                );
                rt::check!(_cmp, v8_fatal, c"old_map_->instance_type() == JS_TYPED_ARRAY_TYPE");
                (*this).new_instance_type = instance_types::JS_DETACHED_TYPED_ARRAY_TYPE;
            }
        }
        DirectHandle::from_handle(Self::update(this))
    }

    /// Prepares for an UpdatePrototype. Similar to reconfigure elements kind,
    /// prototype transitions are put first. I.e., a prototype transition for
    /// `{__proto__: foo, a: 1}.__proto__ = bar` produces the following graph:
    ///
    ///   foo {} -- foo {a}
    ///    \
    ///     bar {} -- bar {a}
    ///
    /// and JSObject::UpdatePrototype performs a map update and instance migration.
    pub unsafe fn apply_prototype_transition(this: *mut Self, prototype: DirectHandle<JSPrototype>) -> Handle<Map> {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        // DCHECK_NE(old_map->prototype(), *prototype);
        // Prototype maps are replaced by deprecation when their prototype changes. No
        // need to add a transition.
        if Map::is_prototype_map((*this).old_map.arrow().arrow().arrow()) {
            return Map::copy_for_prototype_transition((*this).isolate, (*this).old_map, prototype);
        }
        (*this).new_prototype = prototype;
        // TODO(olivf): The updated map can have more generic field types than the
        // source map. This is ok, since UpdatePrototype also does an instance
        // migration. If we wanted to avoid the migration for most cases, we could
        // potentially back-propagate generalizations here.
        Self::update(this)
    }

    /// Prepares for updating deprecated map to most up-to-date non-deprecated
    /// version and performs the steps 1-6.
    pub unsafe fn update(this: *mut Self) -> Handle<Map> {
        let _mutex_guard = rt::scoped(MutexGuard::new(Isolate::map_updater_access((*this).isolate)));
        Self::update_impl(this)
    }

    /// Prepares for updating deprecated map to most up-to-date non-deprecated
    /// version and performs the steps 1-6.
    /// Unlike the Update() entry point it doesn't lock the map_updater_access
    /// mutex.
    pub unsafe fn update_impl(this: *mut Self) -> Handle<Map> {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        // DCHECK_IMPLIES(new_prototype.is_null() && new_elements_kind == old_map->elements_kind() &&
        //     new_instance_type == old_map->instance_type(), old_map->is_deprecated());
        if matches!(Self::find_root_map(this), MapUpdaterState::End) {
            return (*this).result_map;
        }
        if matches!(Self::find_target_map(this), MapUpdaterState::End) {
            return (*this).result_map;
        }
        if matches!(Self::construct_new_map(this), MapUpdaterState::AtIntegrityLevelSource) {
            Self::construct_new_map_with_integrity_level_transition(this);
        }
        let _cmp = cmp_eq_impl_map_updater_state(MapUpdaterState::End, (*this).state);
        rt::check!(_cmp, v8_fatal, c"kEnd == state_");
        if FlagValues::FAST_MAP_UPDATE.to_value() && Map::is_deprecated((*this).old_map.arrow().arrow().arrow()) {
            TransitionsAccessor::set_migration_target((*this).isolate, (*this).old_map, (*this).result_map.deref());
        }
        (*this).result_map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegrityLevelTransitionInfo {
    pub has_integrity_level_transition: bool,
    pub integrity_level: PropertyAttributes,
    pub integrity_level_source_map: Tagged<Map>,
    pub integrity_level_symbol: Tagged<Symbol>,
}

impl IntegrityLevelTransitionInfo {
    #[inline]
    pub unsafe fn new(map: Tagged<Map>) -> Self {
        Self {
            has_integrity_level_transition: false,
            integrity_level: NONE,
            integrity_level_source_map: map,
            integrity_level_symbol: Tagged::new(),
        }
    }
}

pub unsafe fn detect_integrity_level_transitions(
    map: Tagged<Map>,
    isolate: *mut Isolate,
    no_gc: *mut DisallowGarbageCollection,
    cmode: ConcurrencyMode,
) -> IntegrityLevelTransitionInfo {
    let mut info = IntegrityLevelTransitionInfo::new(map);
    // Figure out the most restrictive integrity level transition (it should
    // be the last one in the transition tree).
    // DCHECK(!map->is_extensible());
    let mut previous = cast::<Map, HeapObject, _, Tagged<Map>>(Map::get_back_pointer(map.arrow()));
    let mut last_transitions = TransitionsAccessor::new(isolate, previous, is_concurrent(cmode));
    if !TransitionsAccessor::has_integrity_level_transition_to(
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
    while !Map::is_extensible(source_map.arrow()) {
        previous = cast::<Map, HeapObject, _, Tagged<Map>>(Map::get_back_pointer(source_map.arrow()));
        let mut transitions = TransitionsAccessor::new(isolate, previous, is_concurrent(cmode));
        if !TransitionsAccessor::has_integrity_level_transition_to(
            &raw mut transitions,
            source_map,
            ptr::null_mut(),
            ptr::null_mut(),
        ) {
            return info;
        }
        source_map = previous;
    }
    // Integrity-level transitions never change number of descriptors.
    check_eq!(
        Map::number_of_own_descriptors(map.arrow()),
        Map::number_of_own_descriptors(source_map.arrow()),
        c"map->NumberOfOwnDescriptors() == source_map->NumberOfOwnDescriptors()"
    );
    info.has_integrity_level_transition = true;
    info.integrity_level_source_map = source_map;
    info
}

impl MapUpdater {
    /// As above but does not mutate maps; instead, we attempt to replay existing
    /// transitions to find an updated map. No lock is taken.
    pub unsafe fn try_update_no_lock(
        isolate: *mut Isolate,
        old_map: Tagged<Map>,
        cmode: ConcurrencyMode,
    ) -> optional<Tagged<Map>> {
        let mut no_gc = DisallowGarbageCollection::new();
        // Check the state of the root map.
        let mut root_map = Map::find_root_map(old_map.arrow());
        // Root maps shall not be deprecated.
        check!(!Map::is_deprecated(root_map.arrow()), c"!root_map->is_deprecated()");
        if Map::prototype(root_map.arrow()).base.base.ne(Map::prototype(old_map.arrow()).base.base) {
            let mut maybe_transition = TransitionsAccessor::get_prototype_transition(
                &mut TransitionsAccessor::new(isolate, root_map, is_concurrent(cmode)),
                TaggedObject::from_tagged_impl(Map::prototype(old_map.arrow()).base.base),
            );
            if !maybe_transition.to_bool() {
                return optional::new();
            }
            root_map = *optional::deref_mut(&raw mut maybe_transition);
        }
        if !Map::equivalent_to_for_transition(
            old_map.arrow(),
            root_map,
            cmode,
            DirectHandle::new(),
            optional::<u16>::new_2(),
        ) {
            return optional::new();
        }
        let from_kind = Map::elements_kind(root_map.arrow());
        let mut to_kind = Map::elements_kind(old_map.arrow());
        let mut info = IntegrityLevelTransitionInfo::new(old_map);
        if !Map::is_extensible(root_map.arrow()) && old_map.base.base.ne(root_map.base.base) {
            return optional::new();
        } else if Map::is_extensible(root_map.arrow()) != Map::is_extensible(old_map.arrow()) {
            // DCHECK(!old_map->is_extensible());
            // DCHECK(root_map->is_extensible());
            info = detect_integrity_level_transitions(old_map, isolate, &raw mut no_gc, cmode);
            // Bail out if there were some private symbol transitions mixed up
            // with the integrity level transitions.
            if !info.has_integrity_level_transition {
                return optional::new();
            }
            // Make sure to replay the original elements kind transitions, before
            // the integrity level transition sets the elements to dictionary mode.
            rt::dcheck!(
                matches!(to_kind, ElementsKind::DICTIONARY_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
                    || is_typed_array_or_rab_gsab_typed_array_elements_kind(to_kind)
                    || is_any_nonextensible_elements_kind(to_kind)
            );
            to_kind = Map::elements_kind(info.integrity_level_source_map.arrow());
        }
        if from_kind != to_kind {
            // Try to follow existing elements kind transitions.
            root_map = Map::lookup_elements_transition_map(root_map.arrow(), isolate, to_kind, cmode);
            if root_map.base.is_null() {
                return optional::new();
            }
            // From here on, use the map with correct elements kind as root map.
        }
        // Replay the transitions as they were before the integrity level transition.
        let mut result =
            Map::try_replay_property_transitions(root_map.arrow(), isolate, info.integrity_level_source_map, cmode);
        if result.base.is_null() {
            return optional::new();
        }
        if info.has_integrity_level_transition {
            // Now replay the integrity level transition.
            result = TransitionsAccessor::search_special(
                &mut TransitionsAccessor::new(isolate, result, is_concurrent(cmode)),
                info.integrity_level_symbol,
            );
        }
        if result.base.is_null() {
            return optional::new();
        }
        // TODO(olivf, 370536107): For investigating crashes. Should become a CHECK
        // again once resolved.
        if Map::elements_kind(old_map.arrow()) != Map::elements_kind(result.arrow()) {
            Isolate::push_stack_trace_and_die(
                isolate,
                c"elements kind mismatch after map update".as_ptr(),
                old_map.base.address() as *mut rt::c_void,
                result.base.address() as *mut rt::c_void,
                root_map.base.address() as *mut rt::c_void,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
        }
        let _cmp = cmp_eq_impl_11(Map::instance_type(old_map.arrow()), Map::instance_type(result.arrow()));
        rt::check!(_cmp, v8_fatal, c"old_map->instance_type() == result->instance_type()");
        optional::from_value(result)
    }

    pub unsafe fn generalize_field(
        this: *mut Self,
        map: DirectHandle<Map>,
        modify_index: InternalIndex,
        new_constness: PropertyConstness,
        new_representation: Representation,
        new_field_type: DirectHandle<FieldType>,
    ) {
        Self::generalize_field_isolate(
            (*this).isolate,
            map,
            modify_index,
            new_constness,
            new_representation,
            new_field_type,
        );
        // DCHECK(*old_descriptors == old_map->instance_descriptors() || *old_descriptors ==
        //     integrity_source_map->instance_descriptors());
    }

    /// When a requested reconfiguration can not be done the result is a copy
    /// of |old_map| in dictionary mode.
    pub unsafe fn normalize(this: *mut Self, reason: *const i8) -> MapUpdaterState {
        (*this).result_map = Map::normalize_instance_type(
            (*this).isolate,
            (*this).old_map,
            (*this).new_instance_type,
            (*this).new_elements_kind,
            (*this).new_prototype,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            reason,
        );
        (*this).state = MapUpdaterState::End;
        // Done.
        (*this).state
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Completes inobject slack tracking for the transition tree starting at the
    /// initial map.
    pub unsafe fn complete_inobject_slack_tracking(isolate: *mut Isolate, initial_map: Tagged<Map>) {
        // Has to be an initial map.
        check!(is_undefined(Map::get_back_pointer(initial_map.arrow())), c"IsUndefined(initial_map->GetBackPointer())");
        let slack = Map::compute_min_object_slack(initial_map.arrow(), isolate);
        rt::dcheck!(slack >= 0);
        let mut transitions = TransitionsAccessor::new(isolate, initial_map, false);
        rt::scoped!(
            function<*const __policy_storage, *mut Tagged<Map>>,
            callback = function::<*const __policy_storage, *mut Tagged<Map>>::new()
        );
        if slack != 0 {
            // Resize the initial map and all maps in its transition tree.
            function::assign_move_(&raw mut callback, &mut MapUpdaterCompleteInobjectSlackTrackingClosure { slack });
        } else {
            // Stop slack tracking for this map.
            function::assign_move_(
                &raw mut callback,
                &mut MapUpdaterCompleteInobjectSlackTrackingClosure_2 { _empty: 0 },
            );
        }
        {
            // The map_updater_access lock is taken here to guarantee atomicity of all
            // related map changes (instead of guaranteeing only atomicity of each
            // single map change). This is needed e.g. by InstancesNeedsRewriting,
            // which expects certain relations between maps to hold.
            //
            // Note: Avoid locking the full_transition_array_access lock inside this
            // call to traverse_transition_tree to prevent dependencies between the two
            // locks.
            let _guard = rt::scoped(MutexGuard::new(Isolate::map_updater_access(isolate)));
            TransitionsAccessor::traverse_transition_tree(&raw mut transitions, &raw const callback);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdaterCompleteInobjectSlackTrackingClosure {
    pub slack: i32,
}

impl MapUpdaterCompleteInobjectSlackTrackingClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged<Map>) {
        // Synchronize with the concurrent sweeper (see
        // `LiveObjectRange::iterator::ReadMapAndSize`): if the sweeper observes
        // this shrunk `instance_size` via an acquire load, a subsequent reload of
        // an object's map is guaranteed to see any map migration that happened
        // before slack tracking completed.
        rt::dcheck!(is_js_object_map(map));
        Map::set_instance_size_with_tag(
            map.arrow(),
            Map::instance_size_from_slack(map.arrow(), (*this).slack),
            RELEASE_STORE,
        );
        Map::set_construction_counter(map.arrow(), Map::NO_SLACK_TRACKING);
        // DCHECK_EQ(old_visitor_id, Map::get_visitor_id(map));
        // DCHECK_EQ(new_unused, map->unused_property_fields());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdaterCompleteInobjectSlackTrackingClosure_2 {
    pub _empty: u8,
}

impl MapUpdaterCompleteInobjectSlackTrackingClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, map: Tagged<Map>) {
        Map::set_construction_counter(map.arrow(), Map::NO_SLACK_TRACKING);
        // DCHECK(!TransitionsAccessor(isolate, map).has_side_step_transitions());
    }
}

rt::forward!(MapUpdaterCompleteInobjectSlackTrackingClosure as CallWithArgs<Tagged<Map>, ()>: call(this: *const Self, map: Tagged<Map>) = Self::call);
rt::forward!(MapUpdaterCompleteInobjectSlackTrackingClosure_2 as CallWithArgs<Tagged<Map>, ()>: call(this: *const Self, map: Tagged<Map>) = Self::call);

impl MapUpdater {
    /// Try to reconfigure property in-place without rebuilding transition tree
    /// and creating new maps. See implementation for details.
    pub unsafe fn try_reconfigure_to_data_field_inplace(this: *mut Self) -> MapUpdaterState {
        // Updating deprecated maps in-place doesn't make sense.
        if Map::is_deprecated((*this).old_map.arrow().arrow().arrow()) {
            return (*this).state;
        }
        if (*this).new_representation.is_none() {
            // Not done yet.
            return (*this).state;
        }
        let old_details =
            DescriptorArray::get_details((*this).old_descriptors.arrow().arrow().arrow(), (*this).modified_descriptor);
        if old_details.attributes() != (*this).new_attributes
            || old_details.kind() != (*this).new_kind
            || old_details.location() != (*this).new_location
        {
            // These changes can't be done in-place.
            // Not done yet.
            return (*this).state;
        }
        let old_representation = old_details.representation();
        if !old_representation.can_be_in_place_changed_to((*this).new_representation) {
            // Not done yet.
            return (*this).state;
        }
        rt::dcheck!((*this).new_kind == old_details.kind());
        rt::dcheck!((*this).new_attributes == old_details.attributes());
        rt::dcheck!(matches!(old_details.location(), PropertyLocation::Field));
        if V8_FLAGS.trace_generalization.to_value() {
            print_generalization(
                (*this).isolate,
                (*this).old_map,
                *stdout.p(),
                c"uninitialized field".as_ptr(),
                (*this).modified_descriptor,
                (*this).old_nof,
                (*this).old_nof,
                false,
                old_representation,
                (*this).new_representation,
                old_details.constness(),
                (*this).new_constness,
                MaybeDirectHandle::from_direct_handle(
                    direct_handle_tagged::<FieldType, Tagged<FieldType, TaggedObject>>(
                        DescriptorArray::get_field_type(
                            (*this).old_descriptors.arrow().arrow().arrow(),
                            (*this).modified_descriptor,
                        ),
                        (*this).isolate,
                    ),
                ),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::from_direct_handle((*this).new_field_type),
                MaybeDirectHandle::new(),
            );
        }
        Self::generalize_field(
            this,
            (*this).old_map,
            (*this).modified_descriptor,
            (*this).new_constness,
            (*this).new_representation,
            (*this).new_field_type,
        );
        // Check that the descriptor array was updated.
        // DCHECK(old_descriptors->get_details(modified_descriptor) .representation() .Equals(new_representation));
        // DCHECK(FieldType::now_is(old_descriptors->get_field_type(modified_descriptor), new_field_type));
        (*this).result_map = indirect_handle_with_isolate((*this).old_map, (*this).isolate);
        (*this).state = MapUpdaterState::End;
        // Done.
        (*this).state
    }

    pub unsafe fn try_save_integrity_level_transitions(this: *mut Self) -> bool {
        // Figure out the most restrictive integrity level transition (it should
        // be the last one in the transition tree).
        let mut previous = DirectHandle::with_object(
            cast::<Map, HeapObject, _, Tagged<Map>>(Map::get_back_pointer((*this).old_map.arrow().arrow().arrow())),
            (*this).isolate,
        );
        let mut integrity_level_symbol = <Tagged<Symbol>>::new();
        let mut last_transitions = TransitionsAccessor::new((*this).isolate, previous.deref(), false);
        if !TransitionsAccessor::has_integrity_level_transition_to(
            &raw mut last_transitions,
            (*this).old_map.deref(),
            &raw mut integrity_level_symbol,
            &raw mut (*this).integrity_level,
        ) {
            // The last transition was not integrity level transition - just bail out.
            // This can happen in the following cases:
            // - there are private symbol transitions following the integrity level
            //   transitions (see crbug.com/v8/8854).
            // - there is a getter added in addition to an existing setter (or a setter
            //   in addition to an existing getter).
            return false;
        }
        (*this).integrity_level_symbol =
            direct_handle_tagged::<Symbol, Tagged<Symbol>>(integrity_level_symbol, (*this).isolate);
        (*this).integrity_source_map = previous;
        // Now walk up the back pointer chain and skip all integrity level
        // transitions. If we encounter any non-integrity level transition interleaved
        // with integrity level transitions, just bail out.
        while !Map::is_extensible((*this).integrity_source_map.arrow().arrow().arrow()) {
            previous = direct_handle_tagged::<Map, Tagged<Map>>(
                cast::<Map, HeapObject, _, Tagged<Map>>(Map::get_back_pointer(
                    (*this).integrity_source_map.arrow().arrow().arrow(),
                )),
                (*this).isolate,
            );
            let mut transitions = TransitionsAccessor::new((*this).isolate, previous.deref(), false);
            if !TransitionsAccessor::has_integrity_level_transition_to(
                &raw mut transitions,
                (*this).integrity_source_map.deref(),
                ptr::null_mut(),
                ptr::null_mut(),
            ) {
                return false;
            }
            (*this).integrity_source_map = previous;
        }
        // Integrity-level transitions never change number of descriptors.
        check_eq!(
            Map::number_of_own_descriptors((*this).old_map.arrow().arrow().arrow()),
            Map::number_of_own_descriptors((*this).integrity_source_map.arrow().arrow().arrow()),
            c"old_map_->NumberOfOwnDescriptors() == integrity_source_map_->NumberOfOwnDescriptors()"
        );
        (*this).has_integrity_level_transition = true;
        (*this).old_descriptors = direct_handle_tagged::<DescriptorArray, Tagged<DescriptorArray>>(
            Map::instance_descriptors((*this).integrity_source_map.arrow().arrow().arrow()),
            (*this).isolate,
        );
        true
    }

    /// Step 1.
    /// - Search the root of the transition tree using find_root_map.
    /// - Find/create a |root_map| with requested |new_elements_kind|.
    pub unsafe fn find_root_map(this: *mut Self) -> MapUpdaterState {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::Initialized));
        if (*this).new_prototype.is_null() {
            (*this).new_prototype = direct_handle_tagged::<JSPrototype, TaggedUnion<JSPrototype>>(
                Map::prototype((*this).old_map.arrow().arrow().arrow()),
                (*this).isolate,
            );
        }
        // Check the state of the root map.
        (*this).root_map =
            handle::<Map, Tagged<Map>>(Map::find_root_map((*this).old_map.arrow().arrow().arrow()), (*this).isolate);
        let from_kind = Map::elements_kind((*this).root_map.arrow().arrow());
        let mut to_kind = (*this).new_elements_kind;
        // Root maps shall not be deprecated.
        check!(!Map::is_deprecated((*this).root_map.arrow().arrow()), c"!root_map_->is_deprecated()");
        // In this first check allow the root map to have the wrong prototype and
        // instance type, as we will deal with these transitions later.
        if !Map::equivalent_to_for_transition(
            (*this).old_map.arrow().arrow().arrow(),
            (*this).root_map.deref(),
            ConcurrencyMode::Synchronous,
            DirectHandle::from_direct_handle_js_prototype(
                direct_handle_tagged::<JSPrototype, TaggedUnion<JSPrototype>>(
                    Map::prototype((*this).root_map.arrow().arrow()),
                    (*this).isolate,
                ),
            ),
            optional::from_value(Map::instance_type((*this).root_map.arrow().arrow())),
        ) {
            return Self::normalize(this, c"Normalize_NotEquivalent".as_ptr());
        } else if !Map::is_extensible((*this).root_map.arrow().arrow())
            && (*this).old_map.deref().base.base.ne((*this).root_map.deref().base.base)
        {
            return Self::normalize(this, c"Normalize_PrivateSymbolsOnNonExtensible".as_ptr());
        } else if Map::is_extensible((*this).old_map.arrow().arrow().arrow())
            != Map::is_extensible((*this).root_map.arrow().arrow())
        {
            // DCHECK(!old_map->is_extensible());
            // DCHECK(root_map->is_extensible());
            // We have an integrity level transition in the tree, let us make a note
            // of that transition to be able to replay it later.
            if !Self::try_save_integrity_level_transitions(this) {
                return Self::normalize(this, c"Normalize_PrivateSymbolsOnNonExtensible".as_ptr());
            }
            // We want to build transitions to the original element kind (before
            // the seal transitions), so change {to_kind} accordingly.
            rt::dcheck!(
                matches!(to_kind, ElementsKind::DICTIONARY_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
                    || is_typed_array_or_rab_gsab_typed_array_elements_kind(to_kind)
                    || is_any_nonextensible_elements_kind(to_kind)
            );
            to_kind = Map::elements_kind((*this).integrity_source_map.arrow().arrow().arrow());
        }
        // TODO(ishell): Add a test for SLOW_SLOPPY_ARGUMENTS_ELEMENTS.
        if from_kind != to_kind
            && !matches!(
                to_kind,
                ElementsKind::DICTIONARY_ELEMENTS
                    | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS
                    | ElementsKind::SLOW_SLOPPY_ARGUMENTS_ELEMENTS
            )
            && !(is_transitionable_fast_elements_kind(from_kind)
                && is_more_general_elements_kind_transition(from_kind, to_kind))
        {
            return Self::normalize(this, c"Normalize_InvalidElementsTransition".as_ptr());
        }
        let root_nof = Map::number_of_own_descriptors((*this).root_map.arrow().arrow());
        if (*this).modified_descriptor.is_found() && (*this).modified_descriptor.as_int() < root_nof {
            let old_details = DescriptorArray::get_details(
                (*this).old_descriptors.arrow().arrow().arrow(),
                (*this).modified_descriptor,
            );
            if old_details.kind() != (*this).new_kind || old_details.attributes() != (*this).new_attributes {
                return Self::normalize(this, c"Normalize_RootModification1".as_ptr());
            }
            if !matches!(old_details.location(), PropertyLocation::Field) {
                return Self::normalize(this, c"Normalize_RootModification2".as_ptr());
            }
            if !Representation::fits_into(&raw const (*this).new_representation, old_details.representation()) {
                return Self::normalize(this, c"Normalize_RootModification4".as_ptr());
            }
            rt::dcheck!(matches!(old_details.kind(), PropertyKind::Data));
            rt::dcheck!(matches!((*this).new_kind, PropertyKind::Data));
            rt::dcheck!(matches!((*this).new_location, PropertyLocation::Field));
            // Modify root map in-place. The generalize_field method is a no-op
            // if the {old_map} is already general enough to hold the requested
            // {new_constness} and {new_field_type}.
            Self::generalize_field(
                this,
                (*this).old_map,
                (*this).modified_descriptor,
                (*this).new_constness,
                old_details.representation(),
                (*this).new_field_type,
            );
        }
        // From here on, use the map with correct elements kind and prototype as root
        // map.
        if Map::prototype((*this).root_map.arrow().arrow()).base.base.ne((*this).new_prototype.deref_3().base.base) {
            let new_root_map_ = Map::transition_to_update_prototype(
                (*this).isolate,
                DirectHandle::from_handle((*this).root_map),
                (*this).new_prototype,
            );
            (*this).root_map = new_root_map_;
            // Still allow the instance type to be off as we will update that next.
            if !Map::equivalent_to_for_transition(
                (*this).old_map.arrow().arrow().arrow(),
                (*this).root_map.deref(),
                ConcurrencyMode::Synchronous,
                DirectHandle::from_direct_handle_js_prototype((*this).new_prototype),
                optional::from_value(Map::instance_type((*this).root_map.arrow().arrow())),
            ) {
                return Self::normalize(this, c"Normalize_NotEquivalent".as_ptr());
            }
        }
        (*this).root_map = Map::as_elements_kind((*this).isolate, DirectHandle::from_handle((*this).root_map), to_kind);
        if Map::instance_type((*this).root_map.arrow().arrow()) != (*this).new_instance_type {
            // Currently we can only encounter one special detached array buffer view
            // transition case.
            let _cmp = cmp_eq_impl_11(
                Map::instance_type((*this).root_map.arrow().arrow()),
                instance_types::JS_TYPED_ARRAY_TYPE,
            );
            rt::check!(_cmp, v8_fatal, c"root_map_->instance_type() == JS_TYPED_ARRAY_TYPE");
            let _cmp = cmp_eq_impl_11((*this).new_instance_type, instance_types::JS_DETACHED_TYPED_ARRAY_TYPE);
            rt::check!(_cmp, v8_fatal, c"new_instance_type_ == JS_DETACHED_TYPED_ARRAY_TYPE");
            (*this).root_map =
                Map::as_detached_typed_array((*this).isolate, DirectHandle::from_handle((*this).root_map));
        }
        check!(Map::equivalent_to_for_transition((*this).old_map.arrow().arrow().arrow(), (*this).root_map.deref(), ConcurrencyMode::Synchronous, DirectHandle::from_direct_handle_js_prototype((*this).new_prototype), optional::from_value_ref((*this).new_instance_type)), c"old_map_->EquivalentToForTransition( *root_map_, ConcurrencyMode::kSynchronous, new_prototype_, new_instance_type_)");
        (*this).state = MapUpdaterState::AtRootMap;
        // Not done yet.
        (*this).state
    }

    /// Step 2.
    /// - Find |target_map|, the newest matching version of this map using the
    ///   "updated" |old_map|'s descriptor array (i.e. whose entry at
    ///   |modify_index| is considered to be of |new_kind| and having
    ///   |new_attributes|) to walk the transition tree. If there was an integrity
    ///   level transition on the path to the old map, use the descriptor array
    ///   of the map preceding the first integrity level transition
    ///   (|integrity_source_map|), and try to replay the integrity level
    ///   transition afterwards.
    pub unsafe fn find_target_map(this: *mut Self) -> MapUpdaterState {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::AtRootMap));
        (*this).target_map = (*this).root_map;
        let root_nof = Map::number_of_own_descriptors((*this).root_map.arrow().arrow());
        let mut range = InternalIndexRange::with_max(root_nof as usize, (*this).old_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let old_details = Self::get_details(this, i);
            let mut tmp_map = Handle::<Map>::new();
            let maybe_tmp_map = TransitionsAccessor::search_transition_isolate(
                (*this).isolate,
                DirectHandle::from_handle((*this).target_map),
                Self::get_key(this, i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.to_handle(&raw mut tmp_map) {
                break;
            }
            let tmp_descriptors =
                DirectHandle::with_object(Map::instance_descriptors(tmp_map.arrow().arrow()), (*this).isolate);
            // Check if target map is incompatible.
            let tmp_details = DescriptorArray::get_details(tmp_descriptors.arrow().arrow().arrow(), i);
            rt::dcheck!(old_details.kind() == tmp_details.kind());
            rt::dcheck!(old_details.attributes() == tmp_details.attributes());
            if matches!(old_details.kind(), PropertyKind::Accessor)
                && !equal_immutable_values(
                    Self::get_value(this, i),
                    DescriptorArray::get_strong_value(tmp_descriptors.arrow().arrow().arrow(), i),
                )
            {
                // TODO(ishell): mutable accessors are not implemented yet.
                return Self::normalize(this, c"Normalize_Incompatible".as_ptr());
            }
            if !is_generalizable_to(old_details.location(), tmp_details.location()) {
                break;
            }
            let mut tmp_representation = tmp_details.representation();
            if !Representation::fits_into(&old_details.representation(), tmp_representation) {
                // Try updating the field in-place to a generalized type.
                let generalized = Representation::generalize(&raw mut tmp_representation, old_details.representation());
                if !tmp_representation.can_be_in_place_changed_to(generalized) {
                    break;
                }
                tmp_representation = generalized;
            }
            if matches!(tmp_details.location(), PropertyLocation::Field) {
                let old_field_type =
                    Self::get_or_compute_field_type(this, i, old_details.location(), tmp_representation);
                Self::generalize_field(
                    this,
                    DirectHandle::from_handle(tmp_map),
                    i,
                    old_details.constness(),
                    tmp_representation,
                    old_field_type,
                );
            } else {
                // kDescriptor: Check that the value matches.
                if !equal_immutable_values(
                    Self::get_value(this, i),
                    DescriptorArray::get_strong_value(tmp_descriptors.arrow().arrow().arrow(), i),
                ) {
                    break;
                }
            }
            // DCHECK(!tmp_map->is_deprecated());
            (*this).target_map = tmp_map;
            InternalIndex::inc(&raw mut begin);
        }
        // Directly change the map if the target map is more general.
        let target_nof = Map::number_of_own_descriptors((*this).target_map.arrow().arrow());
        if target_nof == (*this).old_nof {
            if (*this).target_map.deref().base.base.ne((*this).old_map.deref().base.base) {
                Map::notify_leaf_map_layout_change((*this).old_map.arrow().arrow().arrow(), (*this).isolate);
            }
            if !(*this).has_integrity_level_transition {
                (*this).result_map = (*this).target_map;
                (*this).state = MapUpdaterState::End;
                // Done.
                return (*this).state;
            }
            // We try to replay the integrity level transition here.
            let maybe_transition = TransitionsAccessor::search_special_isolate(
                (*this).isolate,
                DirectHandle::from_handle((*this).target_map),
                (*this).integrity_level_symbol.deref(),
            );
            if maybe_transition.to_handle(&raw mut (*this).result_map) {
                (*this).state = MapUpdaterState::End;
                // Done.
                return (*this).state;
            }
        }
        // Find the last compatible target map in the transition tree.
        let mut range_2 = InternalIndexRange::with_max(target_nof as usize, (*this).old_nof as usize);
        let mut begin_2 = InternalIndexRange::begin(&raw mut range_2);
        let end_2 = InternalIndexRange::end(&raw mut range_2);
        while begin_2.ne(end_2) {
            let i = InternalIndex::deref(&raw mut begin_2);
            let old_details = Self::get_details(this, i);
            let mut tmp_map = Handle::<Map>::new();
            let maybe_tmp_map = TransitionsAccessor::search_transition_isolate(
                (*this).isolate,
                DirectHandle::from_handle((*this).target_map),
                Self::get_key(this, i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.to_handle(&raw mut tmp_map) {
                break;
            }
            let tmp_descriptors =
                DirectHandle::with_object(Map::instance_descriptors(tmp_map.arrow().arrow()), (*this).isolate);
            if matches!(old_details.kind(), PropertyKind::Accessor)
                && !equal_immutable_values(
                    Self::get_value(this, i),
                    DescriptorArray::get_strong_value(tmp_descriptors.arrow().arrow().arrow(), i),
                )
            {
                return Self::normalize(this, c"Normalize_Incompatible".as_ptr());
            }
            // DCHECK(!tmp_map->is_deprecated());
            (*this).target_map = tmp_map;
            InternalIndex::inc(&raw mut begin_2);
        }
        (*this).state = MapUpdaterState::AtTargetMap;
        // Not done yet.
        (*this).state
    }

    /// Step 3.
    /// - Merge/generalize the "updated" descriptor array of the |old_map| and
    ///   descriptor array of the |target_map|.
    /// - Generalize the |modified_descriptor| using |new_representation| and
    ///   |new_field_type|.
    pub unsafe fn build_descriptor_array(this: *mut Self) -> DirectHandle<DescriptorArray> {
        let instance_type = Map::instance_type((*this).old_map.arrow().arrow().arrow());
        let target_nof = Map::number_of_own_descriptors((*this).target_map.arrow().arrow());
        let target_descriptors =
            DirectHandle::with_object(Map::instance_descriptors((*this).target_map.arrow().arrow()), (*this).isolate);
        let in_object_field_count = Map::get_in_object_properties((*this).target_map.arrow().arrow());
        let target_in_object_start =
            Map::get_in_object_properties_start_in_words((*this).target_map.arrow().arrow()) as i32;
        // Allocate a new descriptor array large enough to hold the required
        // descriptors, with minimally the exact same size as the old descriptor
        // array.
        let new_slack = (*max(
            &raw const (*this).old_nof,
            &(DescriptorArray::number_of_descriptors((*this).old_descriptors.arrow().arrow().arrow()) as i32),
        ))
        .wrapping_sub((*this).old_nof);
        let new_descriptors = DirectHandle::from_handle(DescriptorArray::allocate::<Isolate, Factory>(
            (*this).isolate,
            (*this).old_nof,
            new_slack,
            AllocationType::Young,
        ));
        // DCHECK(new_descriptors->number_of_all_descriptors() > target_descriptors->number_of_all_descriptors() ||
        //     new_descriptors->number_of_slack_descriptors() > 0 || new_descriptors->number_of_descriptors() ==
        //     old_descriptors->number_of_descriptors());
        // DCHECK(new_descriptors->number_of_descriptors() == old_nof);
        let root_nof = Map::number_of_own_descriptors((*this).root_map.arrow().arrow());
        // Given that we passed root modification check in find_root_map() so
        // the root descriptors are either not modified at all or already more
        // general than we requested. Take |root_nof| entries as is.
        // 0 -> |root_nof|
        let mut current_field_index: i32 = 0;
        let mut range = InternalIndexRange::new(root_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let old_details = DescriptorArray::get_details((*this).old_descriptors.arrow().arrow().arrow(), i);
            if matches!(old_details.location(), PropertyLocation::Field) {
                rt::dcheck!(old_details.is_in_object() == (current_field_index < in_object_field_count));
                current_field_index = current_field_index.wrapping_add(old_details.field_width_in_words());
            }
            DescriptorArray::set_name(
                new_descriptors.arrow().arrow().arrow(),
                i,
                Self::get_key(this, i),
                DescriptorArray::get_value((*this).old_descriptors.arrow().arrow().arrow(), i),
                old_details,
            );
            InternalIndex::inc(&raw mut begin);
        }
        // Merge "updated" old_descriptor entries with target_descriptor entries.
        // |root_nof| -> |target_nof|
        let mut range_2 = InternalIndexRange::with_max(root_nof as usize, target_nof as usize);
        let mut begin_2 = InternalIndexRange::begin(&raw mut range_2);
        let end_2 = InternalIndexRange::end(&raw mut range_2);
        while begin_2.ne(end_2) {
            let i = InternalIndex::deref(&raw mut begin_2);
            let key = DirectHandle::with_object(Self::get_key(this, i), (*this).isolate);
            let old_details = Self::get_details(this, i);
            let target_details = DescriptorArray::get_details(target_descriptors.arrow().arrow().arrow(), i);
            let next_kind = old_details.kind();
            let next_attributes = old_details.attributes();
            rt::dcheck!(next_kind == target_details.kind());
            rt::dcheck!(next_attributes == target_details.attributes());
            let next_constness = generalize_constness(old_details.constness(), target_details.constness());
            // Note: failed values equality check does not invalidate per-object
            // property constness.
            let next_location: PropertyLocation = if matches!(old_details.location(), PropertyLocation::Field)
                || matches!(target_details.location(), PropertyLocation::Field)
                || !equal_immutable_values(
                    DescriptorArray::get_strong_value(target_descriptors.arrow().arrow().arrow(), i),
                    Self::get_value(this, i),
                ) {
                PropertyLocation::Field
            } else {
                PropertyLocation::Descriptor
            };
            // Ensure that mutable values are stored in fields.
            rt::dcheck!(
                !matches!(next_constness, PropertyConstness::Mutable)
                    || matches!(next_location, PropertyLocation::Field)
            );
            let mut next_representation =
                Representation::generalize(&mut old_details.representation(), target_details.representation());
            if matches!(next_location, PropertyLocation::Field) {
                let old_field_type =
                    Self::get_or_compute_field_type(this, i, old_details.location(), next_representation);
                let target_field_type = Self::get_or_compute_field_type_descriptor_array(
                    this,
                    target_descriptors,
                    i,
                    target_details.location(),
                    next_representation,
                );
                let mut next_field_type = generalize_field_type(
                    old_details.representation(),
                    old_field_type,
                    next_representation,
                    target_field_type,
                    (*this).isolate,
                );
                Map::generalize_if_can_have_transitionable_fast_elements_kind(
                    (*this).isolate,
                    instance_type,
                    &raw mut next_representation,
                    &raw mut next_field_type,
                );
                let wrapped_type = Map::wrap_field_type(next_field_type);
                rt::local!(d = Descriptor::construct());
                let is_in_object = current_field_index < in_object_field_count;
                let offset_in_words: i32 = if is_in_object {
                    target_in_object_start.wrapping_add(current_field_index)
                } else {
                    PropertyArray::offset_of_element_at(current_field_index.wrapping_sub(in_object_field_count))
                        / TAGGED_SIZE
                };
                if matches!(next_kind, PropertyKind::Data) {
                    *d = Descriptor::data_field(
                        key,
                        {
                            let mut v = rt::room!(FieldStorageLocation);
                            v.offset_in_words = offset_in_words as u16;
                            v.is_in_object = is_in_object;
                            v
                        },
                        next_attributes,
                        next_constness,
                        next_representation,
                        &raw const wrapped_type,
                    );
                } else {
                    // TODO(ishell): mutable accessors are not implemented yet.
                    unimplemented!();
                }
                current_field_index =
                    current_field_index.wrapping_add(Descriptor::get_details(d).field_width_in_words());
                DescriptorArray::set(new_descriptors.arrow().arrow().arrow(), i, d);
            } else {
                rt::dcheck!(matches!(next_location, PropertyLocation::Descriptor));
                rt::dcheck!(matches!(next_constness, PropertyConstness::Const));
                let value = DirectHandle::<Object>::with_object_object(Self::get_value(this, i), (*this).isolate);
                rt::dcheck!(matches!(next_kind, PropertyKind::Accessor));
                let mut d = Descriptor::accessor_constant(key, value, next_attributes);
                DescriptorArray::set(new_descriptors.arrow().arrow().arrow(), i, &raw mut d);
            }
            InternalIndex::inc(&raw mut begin_2);
        }
        // Take "updated" old_descriptor entries.
        // |target_nof| -> |old_nof|
        let mut range_3 = InternalIndexRange::with_max(target_nof as usize, (*this).old_nof as usize);
        let mut begin_3 = InternalIndexRange::begin(&raw mut range_3);
        let end_3 = InternalIndexRange::end(&raw mut range_3);
        while begin_3.ne(end_3) {
            let i = InternalIndex::deref(&raw mut begin_3);
            let old_details = Self::get_details(this, i);
            let key = DirectHandle::with_object(Self::get_key(this, i), (*this).isolate);
            let next_kind = old_details.kind();
            let next_attributes = old_details.attributes();
            let next_constness = old_details.constness();
            let next_location = old_details.location();
            let mut next_representation = old_details.representation();
            if matches!(next_location, PropertyLocation::Field) {
                let mut next_field_type =
                    Self::get_or_compute_field_type(this, i, old_details.location(), next_representation);
                // If the |new_elements_kind| is still transitionable then the old map's
                // elements kind is also transitionable and therefore the old descriptors
                // array must already have generalized field type.
                check_implies!((*this).is_transitionable_fast_elements_kind, Map::is_most_general_field_type(next_representation, next_field_type.deref_field_type()), c"is_transitionable_fast_elements_kind_ implies Map::IsMostGeneralFieldType(next_representation, *next_field_type)");
                let wrapped_type = Map::wrap_field_type(next_field_type);
                rt::local!(d = Descriptor::construct());
                let is_in_object = current_field_index < in_object_field_count;
                let offset_in_words: i32 = if is_in_object {
                    target_in_object_start.wrapping_add(current_field_index)
                } else {
                    PropertyArray::offset_of_element_at(current_field_index.wrapping_sub(in_object_field_count))
                        / TAGGED_SIZE
                };
                if matches!(next_kind, PropertyKind::Data) {
                    *d = Descriptor::data_field(
                        key,
                        {
                            let mut v = rt::room!(FieldStorageLocation);
                            v.offset_in_words = offset_in_words as u16;
                            v.is_in_object = is_in_object;
                            v
                        },
                        next_attributes,
                        next_constness,
                        next_representation,
                        &raw const wrapped_type,
                    );
                } else {
                    // TODO(ishell): mutable accessors are not implemented yet.
                    unimplemented!();
                }
                current_field_index =
                    current_field_index.wrapping_add(Descriptor::get_details(d).field_width_in_words());
                DescriptorArray::set(new_descriptors.arrow().arrow().arrow(), i, d);
            } else {
                rt::dcheck!(matches!(next_location, PropertyLocation::Descriptor));
                rt::dcheck!(matches!(next_constness, PropertyConstness::Const));
                let value = DirectHandle::<Object>::with_object_object(Self::get_value(this, i), (*this).isolate);
                rt::local!(d = Descriptor::construct());
                if matches!(next_kind, PropertyKind::Data) {
                    *d = Descriptor::data_constant(key, value, next_attributes);
                } else {
                    rt::dcheck!(matches!(next_kind, PropertyKind::Accessor));
                    *d = Descriptor::accessor_constant(key, value, next_attributes);
                }
                DescriptorArray::set(new_descriptors.arrow().arrow().arrow(), i, d);
            }
            InternalIndex::inc(&raw mut begin_3);
        }
        DescriptorArray::sort(new_descriptors.arrow().arrow().arrow());
        new_descriptors
    }

    /// Step 4.
    /// - Walk the tree again starting from the root towards |target_map|. Stop at
    ///   |split_map|, the first map whose descriptor array does not match the
    ///   merged descriptor array.
    pub unsafe fn find_split_map(this: *mut Self, descriptors: DirectHandle<DescriptorArray>) -> DirectHandle<Map> {
        let root_nof = Map::number_of_own_descriptors((*this).root_map.arrow().arrow());
        let mut current = (*this).root_map.deref();
        let mut range = InternalIndexRange::with_max(root_nof as usize, (*this).old_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            let name = DescriptorArray::get_key(descriptors.arrow().arrow().arrow(), i);
            let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), i);
            let next = TransitionsAccessor::search_transition(
                &mut TransitionsAccessor::new((*this).isolate, current, false),
                name,
                details.kind(),
                details.attributes(),
            );
            if next.base.is_null() {
                break;
            }
            let next_descriptors = Map::instance_descriptors(next.arrow());
            let next_details = DescriptorArray::get_details(next_descriptors.arrow(), i);
            rt::dcheck!(details.kind() == next_details.kind());
            rt::dcheck!(details.attributes() == next_details.attributes());
            if details.constness() != next_details.constness() {
                break;
            }
            if details.location() != next_details.location() {
                break;
            }
            if !details.representation().equals(next_details.representation()) {
                break;
            }
            if matches!(next_details.location(), PropertyLocation::Field) {
                let next_field_type = DescriptorArray::get_field_type(next_descriptors.arrow(), i);
                if !FieldType::now_is(
                    DescriptorArray::get_field_type(descriptors.arrow().arrow().arrow(), i),
                    next_field_type,
                ) {
                    break;
                }
            } else if !equal_immutable_values(
                DescriptorArray::get_strong_value(descriptors.arrow().arrow().arrow(), i),
                DescriptorArray::get_strong_value(next_descriptors.arrow(), i),
            ) {
                break;
            }
            current = next;
            InternalIndex::inc(&raw mut begin);
        }
        direct_handle_tagged::<Map, Tagged<Map>>(current, (*this).isolate)
    }

    /// Step 5.
    /// - If |target_map| == |split_map|, |target_map| is in the expected state.
    ///   Return it.
    /// - Otherwise, invalidate the outdated transition target from |target_map|,
    ///   and replace its transition tree with a new branch for the updated
    ///   descriptors.
    pub unsafe fn construct_new_map(this: *mut Self) -> MapUpdaterState {
        let new_descriptors = Self::build_descriptor_array(this);
        let split_map = Self::find_split_map(this, new_descriptors);
        let split_nof = Map::number_of_own_descriptors(split_map.arrow().arrow().arrow());
        if (*this).old_nof == split_nof {
            check!((*this).has_integrity_level_transition, c"has_integrity_level_transition_");
            (*this).state = MapUpdaterState::AtIntegrityLevelSource;
            return (*this).state;
        }
        let split_index = InternalIndex::new(split_nof as usize);
        let split_details = Self::get_details(this, split_index);
        // Invalidate a transition target at |key|.
        let maybe_transition = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
            (*this).isolate,
            split_map,
            Self::get_key(this, split_index),
            split_details.kind(),
            split_details.attributes(),
        ));
        if !maybe_transition.is_null() {
            Map::deprecate_transition_tree(
                maybe_transition.to_handle_checked().arrow().arrow().arrow(),
                (*this).isolate,
            );
        }
        // If |maybe_transition| is not nullptr then the transition array already
        // contains entry for given descriptor. This means that the transition
        // could be inserted regardless of whether transitions array is full or not.
        if maybe_transition.is_null() && !TransitionsAccessor::can_have_more_transitions((*this).isolate, split_map) {
            return Self::normalize(this, c"Normalize_CantHaveMoreTransitions".as_ptr());
        }
        Map::notify_leaf_map_layout_change((*this).old_map.arrow().arrow().arrow(), (*this).isolate);
        if V8_FLAGS.trace_generalization.to_value() && (*this).modified_descriptor.is_found() {
            let old_details = DescriptorArray::get_details(
                (*this).old_descriptors.arrow().arrow().arrow(),
                (*this).modified_descriptor,
            );
            let new_details =
                DescriptorArray::get_details(new_descriptors.arrow().arrow().arrow(), (*this).modified_descriptor);
            let mut old_field_type = MaybeDirectHandle::<FieldType>::new();
            let mut new_field_type = MaybeDirectHandle::<FieldType>::new();
            let mut old_value = MaybeDirectHandle::<Object>::new();
            let mut new_value = MaybeDirectHandle::<Object>::new();
            if matches!(old_details.location(), PropertyLocation::Field) {
                old_field_type = MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                    FieldType,
                    Tagged<FieldType, TaggedObject>,
                >(
                    DescriptorArray::get_field_type(
                        (*this).old_descriptors.arrow().arrow().arrow(),
                        (*this).modified_descriptor,
                    ),
                    (*this).isolate,
                ));
            } else {
                old_value = MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Object, TaggedObject>(
                    DescriptorArray::get_strong_value(
                        (*this).old_descriptors.arrow().arrow().arrow(),
                        (*this).modified_descriptor,
                    ),
                    (*this).isolate,
                ));
            }
            if matches!(new_details.location(), PropertyLocation::Field) {
                new_field_type = MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<
                    FieldType,
                    Tagged<FieldType, TaggedObject>,
                >(
                    DescriptorArray::get_field_type(
                        new_descriptors.arrow().arrow().arrow(),
                        (*this).modified_descriptor,
                    ),
                    (*this).isolate,
                ));
            } else {
                new_value = MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<Object, TaggedObject>(
                    DescriptorArray::get_strong_value(
                        new_descriptors.arrow().arrow().arrow(),
                        (*this).modified_descriptor,
                    ),
                    (*this).isolate,
                ));
            }
            print_generalization(
                (*this).isolate,
                (*this).old_map,
                *stdout.p(),
                rt::EMPTY.as_ptr(),
                (*this).modified_descriptor,
                split_nof,
                (*this).old_nof,
                matches!(old_details.location(), PropertyLocation::Descriptor)
                    && matches!((*this).new_location, PropertyLocation::Field),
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
        let new_map = Map::add_missing_transitions((*this).isolate, split_map, new_descriptors);
        let had_any_enum_cache = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            EnumCache::keys(
                DescriptorArray::enum_cache(Map::instance_descriptors(split_map.arrow().arrow().arrow()).arrow())
                    .arrow(),
            )
            .arrow() as *const FixedArrayBase,
        )) > 0
            || *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                EnumCache::keys(DescriptorArray::enum_cache((*this).old_descriptors.arrow().arrow().arrow()).arrow())
                    .arrow() as *const FixedArrayBase,
            )) > 0;
        // Deprecated part of the transition tree is no longer reachable, so replace
        // current instance descriptors in the "survived" part of the tree with
        // the new descriptors to maintain descriptors sharing invariant.
        Map::replace_descriptors(split_map.arrow().arrow().arrow(), (*this).isolate, new_descriptors.deref());
        // If the old descriptors had an enum cache (or if {split_map}'s descriptors
        // had one), make sure the new ones do too.
        if had_any_enum_cache && Map::number_of_enumerable_properties(new_map.arrow().arrow()) > 0 {
            FastKeyAccumulator::initialize_fast_property_enum_cache(
                (*this).isolate,
                DirectHandle::from_handle(new_map),
                Map::number_of_enumerable_properties(new_map.arrow().arrow()),
                AllocationType::Old,
            );
        }
        if (*this).has_integrity_level_transition {
            (*this).target_map = new_map;
            (*this).state = MapUpdaterState::AtIntegrityLevelSource;
        } else {
            (*this).result_map = new_map;
            (*this).state = MapUpdaterState::End;
        }
        // Done.
        (*this).state
    }

    /// Step 6.
    /// - If the |old_map| had integrity level transition, create the new map
    ///   for it.
    pub unsafe fn construct_new_map_with_integrity_level_transition(this: *mut Self) -> MapUpdaterState {
        rt::dcheck!(matches!((*this).state, MapUpdaterState::AtIntegrityLevelSource));
        if !TransitionsAccessor::can_have_more_transitions(
            (*this).isolate,
            DirectHandle::from_handle((*this).target_map),
        ) {
            return Self::normalize(this, c"Normalize_CantHaveMoreTransitions".as_ptr());
        }
        (*this).result_map = Map::copy_for_prevent_extensions(
            (*this).isolate,
            DirectHandle::from_handle((*this).target_map),
            (*this).integrity_level,
            (*this).integrity_level_symbol,
            c"CopyForPreventExtensions".as_ptr(),
            matches!(Map::elements_kind((*this).old_map.arrow().arrow().arrow()), ElementsKind::DICTIONARY_ELEMENTS),
        );
        // DCHECK_IMPLIES(old_map->elements_kind() == DICTIONARY_ELEMENTS, result_map->elements_kind() ==
        //     DICTIONARY_ELEMENTS);
        (*this).state = MapUpdaterState::End;
        (*this).state
    }
}

pub unsafe fn print_reconfiguration(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    file: *mut IOFILE,
    modify_index: InternalIndex,
    kind: PropertyKind,
    attributes: PropertyAttributes,
) {
    rt::object!(os = OFStream::construct(file));
    print_str(os as *mut ostream, c"[reconfiguring]".as_ptr());
    let name = DescriptorArray::get_key(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), modify_index);
    if is_string_heap_object(name.base) {
        String::print_on(cast::<String, Name, _, Tagged<String>>(name).arrow(), file);
    } else {
        print_str(
            ostream::shl_void(
                print_str(os as *mut ostream, c"{symbol ".as_ptr()),
                name.base.base.ptr() as *mut rt::c_void,
            ),
            c"}".as_ptr(),
        );
    }
    print_str(
        print_str(
            print_str(os as *mut ostream, c": ".as_ptr()),
            if matches!(kind, PropertyKind::Data) { c"kData".as_ptr() } else { c"ACCESSORS".as_ptr() },
        ),
        c", attrs: ".as_ptr(),
    );
    print_str(print_property_attributes(os as *mut ostream, &raw const attributes), c" [".as_ptr());
    JavaScriptFrame::print_top(isolate, file, false, true);
    print_str(os as *mut ostream, c"]\n".as_ptr());
}

impl MapUpdater {
    pub unsafe fn reconfigure_existing_property(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        descriptor: InternalIndex,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
    ) -> Handle<Map> {
        // Dictionaries have to be reconfigured in-place.
        // DCHECK(!map->is_dictionary_map());
        rt::dcheck!(matches!(kind, PropertyKind::Data)); // Only Data case is supported so far.
        if !is_map_heap_object(Map::get_back_pointer(map.arrow().arrow().arrow())) {
            // There is no benefit from reconstructing transition tree for maps without
            // back pointers, normalize and try to hit the map cache instead.
            return Map::normalize(
                isolate,
                map,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                c"Normalize_AttributesMismatchProtoMap".as_ptr(),
            );
        }
        if V8_FLAGS.trace_generalization.to_value() {
            print_reconfiguration(isolate, map, *stdout.p(), descriptor, kind, attributes);
        }
        {
            rt::local!(t = Self::construct(isolate, map));
            Self::reconfigure_to_data_field(
                t,
                descriptor,
                attributes,
                constness,
                Representation::none(),
                FieldType::none_with_isolate(isolate),
            )
        }
    }

    /// Update field type of the given descriptor to new representation and new
    /// type. The type must be prepared for storing in descriptor array:
    /// it must be either a simple type or a map wrapped in a weak cell.
    pub unsafe fn update_field_type(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        descriptor: InternalIndex,
        name: DirectHandle<Name>,
        new_constness: PropertyConstness,
        mut new_representation: Representation,
        new_type: DirectHandle<FieldType>,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // We store raw pointers in the queue, so no allocations are allowed.
        let mut no_gc = DisallowGarbageCollection::new();
        let mut details =
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), descriptor);
        if !matches!(details.location(), PropertyLocation::Field) {
            return;
        }
        let _cmp = cmp_eq_impl_property_kind(PropertyKind::Data, details.kind());
        rt::check!(_cmp, v8_fatal, c"PropertyKind::kData == details.kind()");
        if new_constness != details.constness() && Map::is_prototype_map(map.arrow().arrow().arrow()) {
            JSObject::invalidate_prototype_chains(map.deref());
        }
        // Use SmallVector with an index cursor for BFS traversal instead of
        // std::queue (backed by std::deque) to avoid a 4 KiB heap allocation for
        // typical transition trees.
        rt::object!(
            SmallVector<Tagged<Map>, 64>,
            backlog = <SmallVector<Tagged<Map>, 64>>::construct::<{ INLINE_SIZE_64 }>()
        );
        SmallVector::push_back(backlog, map.deref());
        rt::object!(
            SmallVector<Tagged<Map>, 16>,
            sidestep_transition = <SmallVector<Tagged<Map>, 16>>::construct::<{ INLINE_SIZE_16 }>()
        );
        let mut i: usize = 0;
        while i < SmallVector::size(backlog) {
            let current = *SmallVector::index_mut(backlog, i);
            i += 1;
            let mut transitions = TransitionsAccessor::new(isolate, current, false);
            TransitionsAccessor::for_each_transition_disallow_garbage_collection(
                &raw mut transitions,
                &raw mut no_gc,
                move |target: Tagged<Map>| {
                    SmallVector::push_back(backlog, target);
                },
                move |target: TaggedObject| {
                    if !target.base.is_smi() && !Map::is_deprecated(cast::<Map, Object, _, Tagged<Map>>(target).arrow())
                    {
                        SmallVector::push_back(sidestep_transition, cast::<Map, Object, _, Tagged<Map>>(target));
                    }
                },
            );
            let descriptors = Map::instance_descriptors(current.arrow());
            details = DescriptorArray::get_details(descriptors.arrow(), descriptor);
            // It is allowed to change representation here only from None
            // to something or from Smi or HeapObject to Tagged.
            check!(details.representation().equals(new_representation) || details.representation().can_be_in_place_changed_to(new_representation), c"details.representation().Equals(new_representation) || details.representation().CanBeInPlaceChangedTo(new_representation)");
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if new_constness == details.constness()
                && new_representation.equals(details.representation())
                && FieldType::equals(
                    DescriptorArray::get_field_type(descriptors.arrow(), descriptor),
                    new_type.deref_field_type(),
                )
            {
                continue;
            }
            rt::dcheck!(!is_class(new_type.deref_field_type()) || new_representation.is_heap_object());
            let wrapped_type = Map::wrap_field_type(new_type);
            let mut d = Descriptor::data_field(
                name,
                details.storage_location(),
                details.attributes(),
                new_constness,
                new_representation,
                &raw const wrapped_type,
            );
            // DCHECK_EQ(descriptors->GetKey(descriptor), *d.key);
            DescriptorArray::replace(descriptors.arrow(), descriptor, &raw mut d);
        }
        for current in
            rt::values(SmallVector::begin_mut(sidestep_transition), SmallVector::end_mut(sidestep_transition))
        {
            let descriptors = Map::instance_descriptors(current.arrow());
            details = DescriptorArray::get_details(descriptors.arrow(), descriptor);
            // Through side-steps we can reach transition trees which are already more
            // generalized. Ensure we don't re-concretize them.
            let cur_new_constness = generalize_constness(new_constness, details.constness());
            let cur_new_representation =
                Representation::generalize(&raw mut new_representation, details.representation());
            let cur_new_type = generalize_field_type(
                details.representation(),
                direct_handle_tagged::<FieldType, Tagged<FieldType, TaggedObject>>(
                    DescriptorArray::get_field_type(descriptors.arrow(), descriptor),
                    isolate,
                ),
                cur_new_representation,
                new_type,
                isolate,
            );
            check!(
                Representation::fits_into(&raw const new_representation, cur_new_representation),
                c"new_representation.fits_into(cur_new_representation)"
            );
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if cur_new_constness != details.constness()
                || !cur_new_representation.equals(details.representation())
                || !FieldType::equals(
                    DescriptorArray::get_field_type(descriptors.arrow(), descriptor),
                    cur_new_type.deref_field_type(),
                )
            {
                Self::generalize_field_isolate(
                    isolate,
                    direct_handle_tagged::<Map, Tagged<Map>>(current, isolate),
                    descriptor,
                    cur_new_constness,
                    cur_new_representation,
                    cur_new_type,
                );
            }
        }
    }

    /// TODO(jgruber): Lock the map-updater mutex.
    pub unsafe fn generalize_field_isolate(
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        modify_index: InternalIndex,
        mut new_constness: PropertyConstness,
        new_representation: Representation,
        mut new_field_type: DirectHandle<FieldType>,
    ) {
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        // Check if we actually need to generalize the field type at all.
        let old_descriptors =
            DirectHandle::with_object(Map::instance_descriptors(map.arrow().arrow().arrow()), isolate);
        let old_details = DescriptorArray::get_details(old_descriptors.arrow().arrow().arrow(), modify_index);
        let old_constness = old_details.constness();
        let old_representation = old_details.representation();
        let old_field_type = DirectHandle::<FieldType>::with_object_field_type(
            DescriptorArray::get_field_type(old_descriptors.arrow().arrow().arrow(), modify_index),
            isolate,
        );
        check_implies!(
            is_class(old_field_type.deref_field_type()),
            old_representation.is_heap_object(),
            c"IsClass(*old_field_type) implies old_representation.IsHeapObject()"
        );
        // Return if the current map is general enough to hold requested constness and
        // representation/field type.
        if is_generalizable_to_property_constness(new_constness, old_constness)
            && old_representation.equals(new_representation)
            && FieldType::now_is_direct_handle(new_field_type.deref_field_type(), old_field_type)
        {
            rt::dcheck!(FieldType::now_is_direct_handle(
                generalize_field_type(old_representation, old_field_type, new_representation, new_field_type, isolate)
                    .deref_field_type(),
                old_field_type
            ));
            return;
        }
        // Determine the field owner.
        let field_owner =
            DirectHandle::with_object(Map::find_field_owner(map.arrow().arrow().arrow(), modify_index), isolate);
        let descriptors =
            DirectHandle::with_object(Map::instance_descriptors(field_owner.arrow().arrow().arrow()), isolate);
        // DCHECK_EQ(*old_field_type, descriptors->get_field_type(modify_index));
        new_field_type =
            generalize_field_type(old_representation, old_field_type, new_representation, new_field_type, isolate);
        new_constness = generalize_constness(old_constness, new_constness);
        let details = DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), modify_index);
        let name = DirectHandle::with_object(
            DescriptorArray::get_key(descriptors.arrow().arrow().arrow(), modify_index),
            isolate,
        );
        Self::update_field_type(
            isolate,
            field_owner,
            modify_index,
            name,
            new_constness,
            new_representation,
            new_field_type,
        );
        rt::dcheck!(!is_class(new_field_type.deref_field_type()) || new_representation.is_heap_object());
        let mut dep_groups = Flags::<u32, u32, u32>::new();
        if new_constness != old_constness {
            Flags::bitor_assign(&raw mut dep_groups, DependentCode::FIELD_CONST_GROUP);
        }
        if !FieldType::equals(new_field_type.deref_field_type(), old_field_type.deref_field_type()) {
            Flags::bitor_assign(&raw mut dep_groups, DependentCode::FIELD_TYPE_GROUP);
        }
        if !new_representation.equals(old_representation) {
            Flags::bitor_assign(&raw mut dep_groups, DependentCode::FIELD_REPRESENTATION_GROUP);
        }
        DependentCode::deoptimize_dependency_groups_tagged(isolate, field_owner.deref(), dep_groups);
        if V8_FLAGS.trace_generalization.to_value() {
            print_generalization(
                isolate,
                map,
                *stdout.p(),
                c"field type generalization".as_ptr(),
                modify_index,
                Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
                Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
                false,
                details.representation(),
                DescriptorArray::get_details(descriptors.arrow().arrow().arrow(), modify_index).representation(),
                old_constness,
                new_constness,
                MaybeDirectHandle::from_direct_handle(old_field_type),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::from_direct_handle(new_field_type),
                MaybeDirectHandle::new(),
            );
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/map_updater.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
