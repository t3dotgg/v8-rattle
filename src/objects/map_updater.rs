// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/map-updater.cc, src/objects/map-updater.h

use crate::instance_types;
use crate::imports::stdout;
use crate::lib::algorithm::max;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, check_eq, check_implies, unimplemented, v8_fatal};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::small_vector::SmallVector;
use crate::src::common::assert_scope::{AllowJSObjectModification, DisallowGarbageCollection};
use crate::src::common::globals::{AllocationType, ConcurrencyMode, RELEASE_STORE, TAGGED_SIZE, is_concurrent};
use crate::src::execution::frames::JavaScriptFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{
    DirectHandle, Handle, Handle_2, direct_handle_tagged, handle, indirect_handle_with_isolate,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::parked_scope::ParkedMutexGuardIf;
use crate::src::objects::casting::cast;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, is_more_general_elements_kind_transition, is_transitionable_fast_elements_kind,
};
use crate::src::objects::field_type::{FieldType, is_class};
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
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::JSPrototype;
use crate::src::utils::ostreams::OFStream;
use rt::{Place as _, Ptr, Text as _};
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
    pub isolate: Ptr<Isolate>,
    pub old_map: DirectHandle<Map>,
    pub old_descriptors: DirectHandle<DescriptorArray>,
    pub root_map: Handle_2<Map>,
    pub target_map: Handle_2<Map>,
    pub result_map: Handle_2<Map>,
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
    pub new_prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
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
    if obj1.eq(obj2.base) {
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
    isolate: Ptr<Isolate>,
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
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    file: Ptr<IOFILE>,
    reason: Ptr<i8>,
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
    print_str(os.cast(), c"[generalizing]".p());
    let name = map.instance_descriptors().get_key(modify_index);
    if is_string_heap_object(name.base) {
        cast::<String, Name, _, Tagged<String>>(name).print_on(file);
    } else {
        print_str(
            print_str(os.cast(), c"{symbol ".p()).shl_void(Ptr::new(name.base.base.ptr() as *mut rt::c_void)),
            c"}".p(),
        );
    }
    print_str(os.cast(), c":".p());
    if descriptor_to_field {
        print_str(os.cast(), c"c".p());
    } else {
        print_str(print_str(os.cast(), old_representation.mnemonic()), c"{".p());
        if old_field_type.is_null() {
            print_brief(os.cast(), Ptr::to(&mut Brief::new(old_value.to_handle_checked_2().deref_object().base)));
        } else {
            FieldType::print_to(old_field_type.to_handle_checked().deref_field_type(), os.cast());
        }
        print_str(print_property_constness(print_str(os.cast(), c";".p()), old_constness), c"}".p());
    }
    print_str(print_str(print_str(os.cast(), c"->".p()), new_representation.mnemonic()), c"{".p());
    if new_field_type.is_null() {
        print_brief(os.cast(), Ptr::to(&mut Brief::new(new_value.to_handle_checked_2().deref_object().base)));
    } else {
        FieldType::print_to(new_field_type.to_handle_checked().deref_field_type(), os.cast());
    }
    print_str(print_property_constness(print_str(os.cast(), c";".p()), new_constness), c"} (".p());
    if rt::strlen(reason) > 0 {
        print_str(os.cast(), reason);
    } else {
        print_str(print_str(os.cast(), c"+".p()).shl_i32(descriptors.wrapping_sub(split)), c" maps".p());
    }
    print_str(os.cast(), c") [".p());
    JavaScriptFrame::print_top(isolate, file, false, true);
    print_str(os.cast(), c"]\n".p());
}

impl MapUpdater {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, old_map: DirectHandle<Map>) {
        self.m().isolate = isolate;
        self.m().old_map = old_map;
        self.m().old_descriptors =
            <DirectHandle<DescriptorArray>>::with_object(old_map.instance_descriptors(), self.isolate);
        self.m().root_map = Handle_2::<Map>::new();
        self.m().target_map = Handle_2::<Map>::new();
        self.m().result_map = Handle_2::<Map>::new();
        self.m().old_nof = self.old_map.number_of_own_descriptors();
        self.m().has_integrity_level_transition = false;
        self.m().integrity_level = NONE;
        self.m().integrity_level_symbol = <DirectHandle<Symbol>>::new();
        self.m().integrity_source_map = <DirectHandle<Map>>::new();
        self.m().state = MapUpdaterState::Initialized;
        self.m().new_elements_kind = self.old_map.elements_kind();
        self.m().new_instance_type = self.old_map.instance_type();
        self.m().is_transitionable_fast_elements_kind = is_transitionable_fast_elements_kind(self.new_elements_kind);
        self.m().new_prototype = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        self.m().modified_descriptor = InternalIndex::not_found();
        self.m().new_kind = PropertyKind::Data;
        self.m().new_attributes = NONE;
        self.m().new_constness = PropertyConstness::Mutable;
        self.m().new_location = PropertyLocation::Field;
        self.m().new_representation = Representation::none();
        self.m().new_field_type = <DirectHandle<FieldType>>::new();
        // We shouldn't try to update remote objects.
        // DCHECK(!is_function_template_info(old_map->find_root_map()->get_constructor()));
    }

    /// Returns name of a |descriptor| property.
    #[inline]
    pub unsafe fn get_key(&self, descriptor: InternalIndex) -> Tagged<Name> { self.old_descriptors.get_key(descriptor) }

    /// Returns property details of a |descriptor| in "updated" |old_descriptors|
    /// array.
    #[inline]
    pub unsafe fn get_details(&self, descriptor: InternalIndex) -> PropertyDetails {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq(self.modified_descriptor) {
            let mut attributes = self.new_attributes;
            // If the original map was sealed or frozen, let's use the old
            // attributes so that we follow the same transition path as before.
            // Note that the user could not have changed the attributes because
            // both seal and freeze make the properties non-configurable. An exception
            // is transitioning from [[Writable]] = true to [[Writable]] = false (this
            // is allowed for frozen and sealed objects). To support it, we use the new
            // attributes if they have [[Writable]] == false.
            if (self.integrity_level == SEALED || self.integrity_level == FROZEN)
                && (self.new_attributes & READ_ONLY) as i32 == 0
            {
                attributes = self.old_descriptors.get_details(descriptor).attributes();
            }
            return PropertyDetails::with_kind_and_location(
                self.new_kind,
                attributes,
                self.new_location,
                self.new_constness,
                self.new_representation,
            );
        }
        self.old_descriptors.get_details(descriptor)
    }

    /// Returns value of a |descriptor| with kDescriptor location in "updated"
    /// |old_descriptors| array.
    #[inline]
    pub unsafe fn get_value(&self, descriptor: InternalIndex) -> TaggedObject {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq(self.modified_descriptor) {
            rt::dcheck!(matches!(self.new_location, PropertyLocation::Descriptor));
            return TaggedObject::new();
        }
        rt::dcheck!(matches!(self.get_details(descriptor).location(), PropertyLocation::Descriptor));
        self.old_descriptors.get_strong_value(descriptor)
    }

    /// Returns field type for a |descriptor| with kField location in "updated"
    /// |old_descriptors| array.
    #[inline]
    pub unsafe fn get_field_type(&self, descriptor: InternalIndex) -> Tagged<FieldType, TaggedObject> {
        rt::dcheck!(descriptor.is_found());
        if descriptor.eq(self.modified_descriptor) {
            rt::dcheck!(matches!(self.new_location, PropertyLocation::Field));
            return self.new_field_type.deref_field_type();
        }
        rt::dcheck!(matches!(self.get_details(descriptor).location(), PropertyLocation::Field));
        self.old_descriptors.get_field_type(descriptor)
    }

    /// If a |descriptor| property in "updated" |old_descriptors| has kField
    /// location then returns its field type, otherwise computes the optimal field
    /// type for the descriptor's value and |representation|. The |location|
    /// value must be a pre-fetched location for |descriptor|.
    #[inline]
    pub unsafe fn get_or_compute_field_type(
        &self,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        rt::dcheck!(descriptor.is_found());
        // |location| is just a pre-fetched get_details(descriptor).location().
        rt::dcheck!(location == self.get_details(descriptor).location());
        if matches!(location, PropertyLocation::Field) {
            direct_handle_tagged::<FieldType, _, Handle_2<FieldType>>(self.get_field_type(descriptor), self.isolate)
        } else {
            Object::optimal_type(self.get_value(descriptor), self.isolate, representation)
        }
    }

    /// If a |descriptor| property in given |descriptors| array has kField
    /// location then returns its field type, otherwise computes the optimal field
    /// type for the descriptor's value and |representation|.
    /// The |location| value must be a pre-fetched location for |descriptor|.
    #[inline]
    pub unsafe fn get_or_compute_field_type_descriptor_array(
        &self,
        descriptors: DirectHandle<DescriptorArray>,
        descriptor: InternalIndex,
        location: PropertyLocation,
        representation: Representation,
    ) -> DirectHandle<FieldType> {
        // |location| is just a pre-fetched get_details(descriptor).location().
        // DCHECK_EQ(descriptors->get_details(descriptor).location(), location);
        if matches!(location, PropertyLocation::Field) {
            direct_handle_tagged::<FieldType, _, Handle_2<FieldType>>(
                descriptors.get_field_type(descriptor),
                self.isolate,
            )
        } else {
            Object::optimal_type(descriptors.get_strong_value(descriptor), self.isolate, representation)
        }
    }

    /// Prepares for reconfiguring of a property at |descriptor| to data field
    /// with given |attributes| and |representation|/|field_type| and
    /// performs the steps 1-6.
    pub unsafe fn reconfigure_to_data_field(
        &self,
        descriptor: InternalIndex,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) -> Handle_2<Map> {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        rt::dcheck!(descriptor.is_found());
        // DCHECK(!old_map->is_dictionary_map());
        rt::object!(
            mutex_guard = ParkedMutexGuardIf::construct(
                self.isolate.main_thread_local_isolate(),
                self.isolate.map_updater_access(),
                true
            )
        );
        self.m().modified_descriptor = descriptor;
        self.m().new_kind = PropertyKind::Data;
        self.m().new_attributes = attributes;
        self.m().new_location = PropertyLocation::Field;
        let old_details = self.old_descriptors.get_details(self.modified_descriptor);
        // If property kind is not reconfigured merge the result with
        // representation/field type from the old descriptor.
        if old_details.kind() == self.new_kind {
            self.m().new_constness = generalize_constness(constness, old_details.constness());
            let old_representation = old_details.representation();
            self.m().new_representation = representation.generalize(old_representation);
            let old_field_type = self.get_or_compute_field_type_descriptor_array(
                self.old_descriptors,
                self.modified_descriptor,
                old_details.location(),
                self.new_representation,
            );
            self.m().new_field_type = generalize_field_type(
                old_representation,
                old_field_type,
                self.new_representation,
                field_type,
                self.isolate,
            );
        } else {
            // We don't know if this is a first property kind reconfiguration
            // and we don't know which value was in this property previously
            // therefore we can't treat such a property as constant.
            self.m().new_constness = PropertyConstness::Mutable;
            self.m().new_representation = representation;
            self.m().new_field_type = field_type;
        }
        Map::generalize_if_can_have_transitionable_fast_elements_kind(
            self.isolate,
            self.old_map.instance_type(),
            self.new_representation.p(),
            self.new_field_type.p(),
        );
        if matches!(self.try_reconfigure_to_data_field_inplace(), MapUpdaterState::End) {
            return self.result_map;
        }
        if matches!(self.find_root_map(), MapUpdaterState::End) {
            return self.result_map;
        }
        if matches!(self.find_target_map(), MapUpdaterState::End) {
            return self.result_map;
        }
        if matches!(self.construct_new_map(), MapUpdaterState::AtIntegrityLevelSource) {
            self.construct_new_map_with_integrity_level_transition();
        }
        let _cmp = matches!(self.state, MapUpdaterState::End);
        rt::check!(_cmp, v8_fatal, c"kEnd == state_");
        self.result_map
    }

    /// Prepares for reconfiguring elements kind and performs the steps 1-6.
    pub unsafe fn reconfigure_elements_kind(&self, elements_kind: ElementsKind) -> DirectHandle<Map> {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        self.m().new_elements_kind = elements_kind;
        self.m().is_transitionable_fast_elements_kind = is_transitionable_fast_elements_kind(self.new_elements_kind);
        DirectHandle::from_handle(self.update())
    }

    pub unsafe fn change_instance_type(&self, instance_type_change: InstanceTypeChange) -> DirectHandle<Map> {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        match instance_type_change {
            InstanceTypeChange::TypedArrayDetaching => {
                check_eq!(
                    self.old_map.instance_type(),
                    instance_types::JS_TYPED_ARRAY_TYPE,
                    c"old_map_->instance_type() == JS_TYPED_ARRAY_TYPE"
                );
                self.m().new_instance_type = instance_types::JS_DETACHED_TYPED_ARRAY_TYPE;
            }
        }
        DirectHandle::from_handle(self.update())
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
    pub unsafe fn apply_prototype_transition(
        &self,
        prototype: DirectHandle<JSPrototype, Handle<JSPrototype>>,
    ) -> Handle_2<Map> {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        // DCHECK_NE(old_map->prototype(), *prototype);
        // Prototype maps are replaced by deprecation when their prototype changes. No
        // need to add a transition.
        if self.old_map.is_prototype_map() {
            return Map::copy_for_prototype_transition(self.isolate, self.old_map, prototype);
        }
        self.m().new_prototype = prototype;
        // TODO(olivf): The updated map can have more generic field types than the
        // source map. This is ok, since UpdatePrototype also does an instance
        // migration. If we wanted to avoid the migration for most cases, we could
        // potentially back-propagate generalizations here.
        self.update()
    }

    /// Prepares for updating deprecated map to most up-to-date non-deprecated
    /// version and performs the steps 1-6.
    pub unsafe fn update(&self) -> Handle_2<Map> {
        let _mutex_guard = rt::scoped(MutexGuard::new(self.isolate.map_updater_access()));
        self.update_impl()
    }

    /// Prepares for updating deprecated map to most up-to-date non-deprecated
    /// version and performs the steps 1-6.
    /// Unlike the Update() entry point it doesn't lock the map_updater_access
    /// mutex.
    pub unsafe fn update_impl(&self) -> Handle_2<Map> {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        // DCHECK_IMPLIES(new_prototype.is_null() && new_elements_kind == old_map->elements_kind() &&
        //     new_instance_type == old_map->instance_type(), old_map->is_deprecated());
        if matches!(self.find_root_map(), MapUpdaterState::End) {
            return self.result_map;
        }
        if matches!(self.find_target_map(), MapUpdaterState::End) {
            return self.result_map;
        }
        if matches!(self.construct_new_map(), MapUpdaterState::AtIntegrityLevelSource) {
            self.construct_new_map_with_integrity_level_transition();
        }
        let _cmp = matches!(self.state, MapUpdaterState::End);
        rt::check!(_cmp, v8_fatal, c"kEnd == state_");
        if FlagValues::FAST_MAP_UPDATE.to_value() && self.old_map.is_deprecated() {
            TransitionsAccessor::set_migration_target(self.isolate, self.old_map, self.result_map.deref());
        }
        self.result_map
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
    isolate: Ptr<Isolate>,
    no_gc: Ptr<DisallowGarbageCollection>,
    cmode: ConcurrencyMode,
) -> IntegrityLevelTransitionInfo {
    let mut info = IntegrityLevelTransitionInfo::new(map);
    // Figure out the most restrictive integrity level transition (it should
    // be the last one in the transition tree).
    // DCHECK(!map->is_extensible());
    let mut previous = cast::<Map, HeapObject, _, Tagged<Map>>(map.get_back_pointer());
    let last_transitions = TransitionsAccessor::new(isolate, previous, is_concurrent(cmode));
    if !last_transitions.has_integrity_level_transition_to(
        map,
        info.integrity_level_symbol.p(),
        info.integrity_level.p(),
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
    while !source_map.is_extensible() {
        previous = cast::<Map, HeapObject, _, Tagged<Map>>(source_map.get_back_pointer());
        let transitions = TransitionsAccessor::new(isolate, previous, is_concurrent(cmode));
        if !transitions.has_integrity_level_transition_to(source_map, Ptr::null(), Ptr::null()) {
            return info;
        }
        source_map = previous;
    }
    // Integrity-level transitions never change number of descriptors.
    check_eq!(
        map.number_of_own_descriptors(),
        source_map.number_of_own_descriptors(),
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
        isolate: Ptr<Isolate>,
        old_map: Tagged<Map>,
        cmode: ConcurrencyMode,
    ) -> optional_3<Tagged<Map>> {
        let mut no_gc = DisallowGarbageCollection::new();
        // Check the state of the root map.
        let mut root_map = old_map.find_root_map();
        // Root maps shall not be deprecated.
        check!(!root_map.is_deprecated(), c"!root_map->is_deprecated()");
        if root_map.prototype().base.base.ne(old_map.prototype().base.base) {
            let maybe_transition = Ptr::to(&mut TransitionsAccessor::new(isolate, root_map, is_concurrent(cmode)))
                .get_prototype_transition(TaggedObject::from_tagged_impl(old_map.prototype().base.base));
            if !maybe_transition.to_bool() {
                return optional_3::new();
            }
            root_map = *maybe_transition.deref_mut_2();
        }
        if !old_map.equivalent_to_for_transition(root_map, cmode, DirectHandle::new(), optional_2::new()) {
            return optional_3::new();
        }
        let from_kind = root_map.elements_kind();
        let mut to_kind = old_map.elements_kind();
        let mut info = IntegrityLevelTransitionInfo::new(old_map);
        if !root_map.is_extensible() && old_map.base.base.ne(root_map.base.base) {
            return optional_3::new();
        } else if root_map.is_extensible() != old_map.is_extensible() {
            // DCHECK(!old_map->is_extensible());
            // DCHECK(root_map->is_extensible());
            info = detect_integrity_level_transitions(old_map, isolate, no_gc.p(), cmode);
            // Bail out if there were some private symbol transitions mixed up
            // with the integrity level transitions.
            if !info.has_integrity_level_transition {
                return optional_3::new();
            }
            // Make sure to replay the original elements kind transitions, before
            // the integrity level transition sets the elements to dictionary mode.
            rt::dcheck!(
                matches!(to_kind, ElementsKind::DICTIONARY_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
                    || is_typed_array_or_rab_gsab_typed_array_elements_kind(to_kind)
                    || is_any_nonextensible_elements_kind(to_kind)
            );
            to_kind = info.integrity_level_source_map.elements_kind();
        }
        if from_kind != to_kind {
            // Try to follow existing elements kind transitions.
            root_map = root_map.lookup_elements_transition_map(isolate, to_kind, cmode);
            if root_map.base.is_null() {
                return optional_3::new();
            }
            // From here on, use the map with correct elements kind as root map.
        }
        // Replay the transitions as they were before the integrity level transition.
        let mut result = root_map.try_replay_property_transitions(isolate, info.integrity_level_source_map, cmode);
        if result.base.is_null() {
            return optional_3::new();
        }
        if info.has_integrity_level_transition {
            // Now replay the integrity level transition.
            result = Ptr::to(&mut TransitionsAccessor::new(isolate, result, is_concurrent(cmode)))
                .search_special(info.integrity_level_symbol);
        }
        if result.base.is_null() {
            return optional_3::new();
        }
        // TODO(olivf, 370536107): For investigating crashes. Should become a CHECK
        // again once resolved.
        if old_map.elements_kind() != result.elements_kind() {
            isolate.push_stack_trace_and_die(
                c"elements kind mismatch after map update".p(),
                Ptr::new(old_map.base.address() as *mut rt::c_void),
                Ptr::new(result.base.address() as *mut rt::c_void),
                Ptr::new(root_map.base.address() as *mut rt::c_void),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
            );
        }
        check_eq!(
            old_map.instance_type(),
            result.instance_type(),
            c"old_map->instance_type() == result->instance_type()"
        );
        optional_3::from_value(result)
    }

    pub unsafe fn generalize_field(
        &self,
        map: DirectHandle<Map>,
        modify_index: InternalIndex,
        new_constness: PropertyConstness,
        new_representation: Representation,
        new_field_type: DirectHandle<FieldType>,
    ) {
        Self::generalize_field_isolate(
            self.isolate,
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
    pub unsafe fn normalize(&self, reason: Ptr<i8>) -> MapUpdaterState {
        self.m().result_map = Map::normalize_instance_type(
            self.isolate,
            self.old_map,
            self.new_instance_type,
            self.new_elements_kind,
            self.new_prototype,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            reason,
        );
        self.m().state = MapUpdaterState::End;
        // Done.
        self.state
    }

    /// Completes inobject slack tracking for the transition tree starting at the
    /// initial map.
    pub unsafe fn complete_inobject_slack_tracking(isolate: Ptr<Isolate>, initial_map: Tagged<Map>) {
        // Has to be an initial map.
        check!(is_undefined(initial_map.get_back_pointer()), c"IsUndefined(initial_map->GetBackPointer())");
        let slack = initial_map.compute_min_object_slack(isolate);
        rt::dcheck!(slack >= 0);
        let transitions = TransitionsAccessor::new(isolate, initial_map, false);
        rt::scoped!(
            function<*const __policy_storage, *mut Tagged<Map>>,
            callback = function::<*const __policy_storage, *mut Tagged<Map>>::new()
        );
        if slack != 0 {
            // Resize the initial map and all maps in its transition tree.
            callback.assign_move_(Ptr::to(&mut MapUpdaterCompleteInobjectSlackTrackingClosure { slack }));
        } else {
            // Stop slack tracking for this map.
            callback.assign_move_(Ptr::to(&mut MapUpdaterCompleteInobjectSlackTrackingClosure_2 { _empty: 0 }));
        }
        // The map_updater_access lock is taken here to guarantee atomicity of all
        // related map changes (instead of guaranteeing only atomicity of each
        // single map change). This is needed e.g. by InstancesNeedsRewriting,
        // which expects certain relations between maps to hold.
        //
        // Note: Avoid locking the full_transition_array_access lock inside this
        // call to traverse_transition_tree to prevent dependencies between the two
        // locks.
        let _guard = rt::scoped(MutexGuard::new(isolate.map_updater_access()));
        transitions.traverse_transition_tree(callback.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MapUpdaterCompleteInobjectSlackTrackingClosure {
    pub slack: i32,
}

impl MapUpdaterCompleteInobjectSlackTrackingClosure {
    #[inline]
    pub unsafe fn call(&self, map: Tagged<Map>) {
        // Synchronize with the concurrent sweeper (see
        // `LiveObjectRange::iterator::ReadMapAndSize`): if the sweeper observes
        // this shrunk `instance_size` via an acquire load, a subsequent reload of
        // an object's map is guaranteed to see any map migration that happened
        // before slack tracking completed.
        rt::dcheck!(is_js_object_map(map));
        map.set_instance_size_with_tag(map.instance_size_from_slack(self.slack), RELEASE_STORE);
        map.set_construction_counter(Map::NO_SLACK_TRACKING);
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
    pub unsafe fn call(&self, map: Tagged<Map>) {
        map.set_construction_counter(Map::NO_SLACK_TRACKING);
        // DCHECK(!TransitionsAccessor(isolate, map).has_side_step_transitions());
    }
}

impl MapUpdater {
    /// Try to reconfigure property in-place without rebuilding transition tree
    /// and creating new maps. See implementation for details.
    pub unsafe fn try_reconfigure_to_data_field_inplace(&self) -> MapUpdaterState {
        // Updating deprecated maps in-place doesn't make sense.
        if self.old_map.is_deprecated() {
            return self.state;
        }
        if self.new_representation.is_none() {
            // Not done yet.
            return self.state;
        }
        let old_details = self.old_descriptors.get_details(self.modified_descriptor);
        if old_details.attributes() != self.new_attributes
            || old_details.kind() != self.new_kind
            || old_details.location() != self.new_location
        {
            // These changes can't be done in-place.
            // Not done yet.
            return self.state;
        }
        let old_representation = old_details.representation();
        if !old_representation.can_be_in_place_changed_to(self.new_representation) {
            // Not done yet.
            return self.state;
        }
        rt::dcheck!(self.new_kind == old_details.kind());
        rt::dcheck!(self.new_attributes == old_details.attributes());
        rt::dcheck!(matches!(old_details.location(), PropertyLocation::Field));
        if V8_FLAGS.trace_generalization.to_value() {
            print_generalization(
                self.isolate,
                self.old_map,
                *stdout.p(),
                c"uninitialized field".p(),
                self.modified_descriptor,
                self.old_nof,
                self.old_nof,
                false,
                old_representation,
                self.new_representation,
                old_details.constness(),
                self.new_constness,
                MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<FieldType, _, Handle_2<FieldType>>(
                    self.old_descriptors.get_field_type(self.modified_descriptor),
                    self.isolate,
                )),
                MaybeDirectHandle::new(),
                MaybeDirectHandle::from_direct_handle(self.new_field_type),
                MaybeDirectHandle::new(),
            );
        }
        self.generalize_field(
            self.old_map,
            self.modified_descriptor,
            self.new_constness,
            self.new_representation,
            self.new_field_type,
        );
        // Check that the descriptor array was updated.
        // DCHECK(old_descriptors->get_details(modified_descriptor) .representation() .Equals(new_representation));
        // DCHECK(FieldType::now_is(old_descriptors->get_field_type(modified_descriptor), new_field_type));
        self.m().result_map = indirect_handle_with_isolate(self.old_map, self.isolate);
        self.m().state = MapUpdaterState::End;
        // Done.
        self.state
    }

    pub unsafe fn try_save_integrity_level_transitions(&self) -> bool {
        // Figure out the most restrictive integrity level transition (it should
        // be the last one in the transition tree).
        let mut previous = <DirectHandle<Map>>::with_object(
            cast::<Map, HeapObject, _, Tagged<Map>>(self.old_map.get_back_pointer()),
            self.isolate,
        );
        let mut integrity_level_symbol = <Tagged<Symbol>>::new();
        let last_transitions = TransitionsAccessor::new(self.isolate, previous.deref(), false);
        if !last_transitions.has_integrity_level_transition_to(
            self.old_map.deref(),
            integrity_level_symbol.p(),
            self.integrity_level.p(),
        ) {
            // The last transition was not integrity level transition - just bail out.
            // This can happen in the following cases:
            // - there are private symbol transitions following the integrity level
            //   transitions (see crbug.com/v8/8854).
            // - there is a getter added in addition to an existing setter (or a setter
            //   in addition to an existing getter).
            return false;
        }
        self.m().integrity_level_symbol =
            direct_handle_tagged::<Symbol, _, Handle_2<Symbol>>(integrity_level_symbol, self.isolate);
        self.m().integrity_source_map = previous;
        // Now walk up the back pointer chain and skip all integrity level
        // transitions. If we encounter any non-integrity level transition interleaved
        // with integrity level transitions, just bail out.
        while !self.integrity_source_map.is_extensible() {
            previous = direct_handle_tagged::<Map, _, Handle_2<Map>>(
                cast::<Map, HeapObject, _, Tagged<Map>>(self.integrity_source_map.get_back_pointer()),
                self.isolate,
            );
            let transitions = TransitionsAccessor::new(self.isolate, previous.deref(), false);
            if !transitions.has_integrity_level_transition_to(
                self.integrity_source_map.deref(),
                Ptr::null(),
                Ptr::null(),
            ) {
                return false;
            }
            self.m().integrity_source_map = previous;
        }
        // Integrity-level transitions never change number of descriptors.
        check_eq!(
            self.old_map.number_of_own_descriptors(),
            self.integrity_source_map.number_of_own_descriptors(),
            c"old_map_->NumberOfOwnDescriptors() == integrity_source_map_->NumberOfOwnDescriptors()"
        );
        self.m().has_integrity_level_transition = true;
        self.m().old_descriptors = direct_handle_tagged::<DescriptorArray, _, Handle_2<DescriptorArray>>(
            self.integrity_source_map.instance_descriptors(),
            self.isolate,
        );
        true
    }

    /// Step 1.
    /// - Search the root of the transition tree using find_root_map.
    /// - Find/create a |root_map| with requested |new_elements_kind|.
    pub unsafe fn find_root_map(&self) -> MapUpdaterState {
        rt::dcheck!(matches!(self.state, MapUpdaterState::Initialized));
        if self.new_prototype.is_null() {
            self.m().new_prototype =
                direct_handle_tagged::<JSPrototype, _, Handle<JSPrototype>>(self.old_map.prototype(), self.isolate);
        }
        // Check the state of the root map.
        self.m().root_map = handle::<_, Handle_2<Map>>(self.old_map.find_root_map(), self.isolate);
        let from_kind = self.root_map.elements_kind();
        let mut to_kind = self.new_elements_kind;
        // Root maps shall not be deprecated.
        check!(!self.root_map.is_deprecated(), c"!root_map_->is_deprecated()");
        // In this first check allow the root map to have the wrong prototype and
        // instance type, as we will deal with these transitions later.
        if !self.old_map.equivalent_to_for_transition(
            self.root_map.deref(),
            ConcurrencyMode::Synchronous,
            DirectHandle::from_direct_handle_js_prototype(direct_handle_tagged(
                self.root_map.prototype(),
                self.isolate,
            )),
            optional_2::from_value(self.root_map.instance_type()),
        ) {
            return self.normalize(c"Normalize_NotEquivalent".p());
        } else if !self.root_map.is_extensible() && self.old_map.deref().base.base.ne(self.root_map.deref().base.base) {
            return self.normalize(c"Normalize_PrivateSymbolsOnNonExtensible".p());
        } else if self.old_map.is_extensible() != self.root_map.is_extensible() {
            // DCHECK(!old_map->is_extensible());
            // DCHECK(root_map->is_extensible());
            // We have an integrity level transition in the tree, let us make a note
            // of that transition to be able to replay it later.
            if !self.try_save_integrity_level_transitions() {
                return self.normalize(c"Normalize_PrivateSymbolsOnNonExtensible".p());
            }
            // We want to build transitions to the original element kind (before
            // the seal transitions), so change {to_kind} accordingly.
            rt::dcheck!(
                matches!(to_kind, ElementsKind::DICTIONARY_ELEMENTS | ElementsKind::SLOW_STRING_WRAPPER_ELEMENTS)
                    || is_typed_array_or_rab_gsab_typed_array_elements_kind(to_kind)
                    || is_any_nonextensible_elements_kind(to_kind)
            );
            to_kind = self.integrity_source_map.elements_kind();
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
            return self.normalize(c"Normalize_InvalidElementsTransition".p());
        }
        let root_nof = self.root_map.number_of_own_descriptors();
        if self.modified_descriptor.is_found() && self.modified_descriptor.as_int() < root_nof {
            let old_details = self.old_descriptors.get_details(self.modified_descriptor);
            if old_details.kind() != self.new_kind || old_details.attributes() != self.new_attributes {
                return self.normalize(c"Normalize_RootModification1".p());
            }
            if !matches!(old_details.location(), PropertyLocation::Field) {
                return self.normalize(c"Normalize_RootModification2".p());
            }
            if !self.new_representation.fits_into(old_details.representation()) {
                return self.normalize(c"Normalize_RootModification4".p());
            }
            rt::dcheck!(matches!(old_details.kind(), PropertyKind::Data));
            rt::dcheck!(matches!(self.new_kind, PropertyKind::Data));
            rt::dcheck!(matches!(self.new_location, PropertyLocation::Field));
            // Modify root map in-place. The generalize_field method is a no-op
            // if the {old_map} is already general enough to hold the requested
            // {new_constness} and {new_field_type}.
            self.generalize_field(
                self.old_map,
                self.modified_descriptor,
                self.new_constness,
                old_details.representation(),
                self.new_field_type,
            );
        }
        // From here on, use the map with correct elements kind and prototype as root
        // map.
        if self.root_map.prototype().base.base.ne(self.new_prototype.deref_2().base.base) {
            let new_root_map_ = Map::transition_to_update_prototype(
                self.isolate,
                DirectHandle::from_handle(self.root_map),
                self.new_prototype,
            );
            self.m().root_map = new_root_map_;
            // Still allow the instance type to be off as we will update that next.
            if !self.old_map.equivalent_to_for_transition(
                self.root_map.deref(),
                ConcurrencyMode::Synchronous,
                DirectHandle::from_direct_handle_js_prototype(self.new_prototype),
                optional_2::from_value(self.root_map.instance_type()),
            ) {
                return self.normalize(c"Normalize_NotEquivalent".p());
            }
        }
        self.m().root_map = Map::as_elements_kind(self.isolate, DirectHandle::from_handle(self.root_map), to_kind);
        if self.root_map.instance_type() != self.new_instance_type {
            // Currently we can only encounter one special detached array buffer view
            // transition case.
            check_eq!(
                self.root_map.instance_type(),
                instance_types::JS_TYPED_ARRAY_TYPE,
                c"root_map_->instance_type() == JS_TYPED_ARRAY_TYPE"
            );
            check_eq!(
                self.new_instance_type,
                instance_types::JS_DETACHED_TYPED_ARRAY_TYPE,
                c"new_instance_type_ == JS_DETACHED_TYPED_ARRAY_TYPE"
            );
            self.m().root_map = Map::as_detached_typed_array(self.isolate, DirectHandle::from_handle(self.root_map));
        }
        check!(self.old_map.equivalent_to_for_transition(self.root_map.deref(), ConcurrencyMode::Synchronous, DirectHandle::from_direct_handle_js_prototype(self.new_prototype), optional_2::from_value_2(self.new_instance_type)), c"old_map_->EquivalentToForTransition( *root_map_, ConcurrencyMode::kSynchronous, new_prototype_, new_instance_type_)");
        self.m().state = MapUpdaterState::AtRootMap;
        // Not done yet.
        self.state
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
    pub unsafe fn find_target_map(&self) -> MapUpdaterState {
        rt::dcheck!(matches!(self.state, MapUpdaterState::AtRootMap));
        self.m().target_map = self.root_map;
        let root_nof = self.root_map.number_of_own_descriptors();
        let range = InternalIndexRange::with_max(root_nof as usize, self.old_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let old_details = self.get_details(i);
            let mut tmp_map = Handle_2::<Map>::new();
            let maybe_tmp_map = TransitionsAccessor::search_transition_isolate(
                self.isolate,
                DirectHandle::from_handle(self.target_map),
                self.get_key(i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.to_handle(tmp_map.p()) {
                break;
            }
            let tmp_descriptors =
                <DirectHandle<DescriptorArray>>::with_object(tmp_map.instance_descriptors(), self.isolate);
            // Check if target map is incompatible.
            let tmp_details = tmp_descriptors.get_details(i);
            rt::dcheck!(old_details.kind() == tmp_details.kind());
            rt::dcheck!(old_details.attributes() == tmp_details.attributes());
            if matches!(old_details.kind(), PropertyKind::Accessor)
                && !equal_immutable_values(self.get_value(i), tmp_descriptors.get_strong_value(i))
            {
                // TODO(ishell): mutable accessors are not implemented yet.
                return self.normalize(c"Normalize_Incompatible".p());
            }
            if !is_generalizable_to(old_details.location(), tmp_details.location()) {
                break;
            }
            let mut tmp_representation = tmp_details.representation();
            if !old_details.representation().fits_into(tmp_representation) {
                // Try updating the field in-place to a generalized type.
                let generalized = tmp_representation.generalize(old_details.representation());
                if !tmp_representation.can_be_in_place_changed_to(generalized) {
                    break;
                }
                tmp_representation = generalized;
            }
            if matches!(tmp_details.location(), PropertyLocation::Field) {
                let old_field_type = self.get_or_compute_field_type(i, old_details.location(), tmp_representation);
                self.generalize_field(
                    DirectHandle::from_handle(tmp_map),
                    i,
                    old_details.constness(),
                    tmp_representation,
                    old_field_type,
                );
            } else {
                // kDescriptor: Check that the value matches.
                if !equal_immutable_values(self.get_value(i), tmp_descriptors.get_strong_value(i)) {
                    break;
                }
            }
            // DCHECK(!tmp_map->is_deprecated());
            self.m().target_map = tmp_map;
            begin.inc();
        }
        // Directly change the map if the target map is more general.
        let target_nof = self.target_map.number_of_own_descriptors();
        if target_nof == self.old_nof {
            if self.target_map.deref().base.base.ne(self.old_map.deref().base.base) {
                self.old_map.notify_leaf_map_layout_change(self.isolate);
            }
            if !self.has_integrity_level_transition {
                self.m().result_map = self.target_map;
                self.m().state = MapUpdaterState::End;
                // Done.
                return self.state;
            }
            // We try to replay the integrity level transition here.
            let maybe_transition = TransitionsAccessor::search_special_isolate(
                self.isolate,
                DirectHandle::from_handle(self.target_map),
                self.integrity_level_symbol.deref(),
            );
            if maybe_transition.to_handle(self.result_map.p()) {
                self.m().state = MapUpdaterState::End;
                // Done.
                return self.state;
            }
        }
        // Find the last compatible target map in the transition tree.
        let range_2 = InternalIndexRange::with_max(target_nof as usize, self.old_nof as usize);
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let i = begin_2.deref();
            let old_details = self.get_details(i);
            let mut tmp_map = Handle_2::<Map>::new();
            let maybe_tmp_map = TransitionsAccessor::search_transition_isolate(
                self.isolate,
                DirectHandle::from_handle(self.target_map),
                self.get_key(i),
                old_details.kind(),
                old_details.attributes(),
            );
            if !maybe_tmp_map.to_handle(tmp_map.p()) {
                break;
            }
            let tmp_descriptors =
                <DirectHandle<DescriptorArray>>::with_object(tmp_map.instance_descriptors(), self.isolate);
            if matches!(old_details.kind(), PropertyKind::Accessor)
                && !equal_immutable_values(self.get_value(i), tmp_descriptors.get_strong_value(i))
            {
                return self.normalize(c"Normalize_Incompatible".p());
            }
            // DCHECK(!tmp_map->is_deprecated());
            self.m().target_map = tmp_map;
            begin_2.inc();
        }
        self.m().state = MapUpdaterState::AtTargetMap;
        // Not done yet.
        self.state
    }

    /// Step 3.
    /// - Merge/generalize the "updated" descriptor array of the |old_map| and
    ///   descriptor array of the |target_map|.
    /// - Generalize the |modified_descriptor| using |new_representation| and
    ///   |new_field_type|.
    pub unsafe fn build_descriptor_array(&self) -> DirectHandle<DescriptorArray> {
        let instance_type = self.old_map.instance_type();
        let target_nof = self.target_map.number_of_own_descriptors();
        let target_descriptors =
            <DirectHandle<DescriptorArray>>::with_object(self.target_map.instance_descriptors(), self.isolate);
        let in_object_field_count = self.target_map.get_in_object_properties();
        let target_in_object_start = self.target_map.get_in_object_properties_start_in_words() as i32;
        // Allocate a new descriptor array large enough to hold the required
        // descriptors, with minimally the exact same size as the old descriptor
        // array.
        let new_slack = (*max(self.old_nof.p(), Ptr::to(&mut (self.old_descriptors.number_of_descriptors() as i32))))
            .wrapping_sub(self.old_nof);
        let new_descriptors = <DirectHandle<DescriptorArray>>::from_handle(DescriptorArray::allocate_isolate(
            self.isolate,
            self.old_nof,
            new_slack,
            AllocationType::Young,
        ));
        // DCHECK(new_descriptors->number_of_all_descriptors() > target_descriptors->number_of_all_descriptors() ||
        //     new_descriptors->number_of_slack_descriptors() > 0 || new_descriptors->number_of_descriptors() ==
        //     old_descriptors->number_of_descriptors());
        // DCHECK(new_descriptors->number_of_descriptors() == old_nof);
        let root_nof = self.root_map.number_of_own_descriptors();
        // Given that we passed root modification check in find_root_map() so
        // the root descriptors are either not modified at all or already more
        // general than we requested. Take |root_nof| entries as is.
        // 0 -> |root_nof|
        let mut current_field_index: i32 = 0;
        let range = InternalIndexRange::new(root_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let old_details = self.old_descriptors.get_details(i);
            if matches!(old_details.location(), PropertyLocation::Field) {
                rt::dcheck!(old_details.is_in_object() == (current_field_index < in_object_field_count));
                current_field_index = current_field_index.wrapping_add(old_details.field_width_in_words());
            }
            new_descriptors.set_name(i, self.get_key(i), self.old_descriptors.get_value(i), old_details);
            begin.inc();
        }
        // Merge "updated" old_descriptor entries with target_descriptor entries.
        // |root_nof| -> |target_nof|
        let range_2 = InternalIndexRange::with_max(root_nof as usize, target_nof as usize);
        let begin_2 = range_2.begin();
        let end_2 = range_2.end();
        while begin_2.ne(end_2) {
            let i = begin_2.deref();
            let key = <DirectHandle<Name>>::with_object(self.get_key(i), self.isolate);
            let old_details = self.get_details(i);
            let target_details = target_descriptors.get_details(i);
            let next_kind = old_details.kind();
            let next_attributes = old_details.attributes();
            rt::dcheck!(next_kind == target_details.kind());
            rt::dcheck!(next_attributes == target_details.attributes());
            let next_constness = generalize_constness(old_details.constness(), target_details.constness());
            // Note: failed values equality check does not invalidate per-object
            // property constness.
            let next_location: PropertyLocation = if matches!(old_details.location(), PropertyLocation::Field)
                || matches!(target_details.location(), PropertyLocation::Field)
                || !equal_immutable_values(target_descriptors.get_strong_value(i), self.get_value(i))
            {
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
                Ptr::to(&mut old_details.representation()).generalize(target_details.representation());
            if matches!(next_location, PropertyLocation::Field) {
                let old_field_type = self.get_or_compute_field_type(i, old_details.location(), next_representation);
                let target_field_type = self.get_or_compute_field_type_descriptor_array(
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
                    self.isolate,
                );
                Map::generalize_if_can_have_transitionable_fast_elements_kind(
                    self.isolate,
                    instance_type,
                    next_representation.p(),
                    next_field_type.p(),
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
                    *d.m() = Descriptor::data_field(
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
                        wrapped_type.p(),
                    );
                } else {
                    // TODO(ishell): mutable accessors are not implemented yet.
                    unimplemented!();
                }
                current_field_index = current_field_index.wrapping_add(d.get_details().field_width_in_words());
                new_descriptors.set(i, d);
            } else {
                rt::dcheck!(matches!(next_location, PropertyLocation::Descriptor));
                rt::dcheck!(matches!(next_constness, PropertyConstness::Const));
                let value = DirectHandle::<Object, Handle<Object>>::with_object_object(self.get_value(i), self.isolate);
                rt::dcheck!(matches!(next_kind, PropertyKind::Accessor));
                let mut d = Descriptor::accessor_constant(key, value, next_attributes);
                new_descriptors.set(i, d.p());
            }
            begin_2.inc();
        }
        // Take "updated" old_descriptor entries.
        // |target_nof| -> |old_nof|
        let range_3 = InternalIndexRange::with_max(target_nof as usize, self.old_nof as usize);
        let begin_3 = range_3.begin();
        let end_3 = range_3.end();
        while begin_3.ne(end_3) {
            let i = begin_3.deref();
            let old_details = self.get_details(i);
            let key = <DirectHandle<Name>>::with_object(self.get_key(i), self.isolate);
            let next_kind = old_details.kind();
            let next_attributes = old_details.attributes();
            let next_constness = old_details.constness();
            let next_location = old_details.location();
            let mut next_representation = old_details.representation();
            if matches!(next_location, PropertyLocation::Field) {
                let mut next_field_type =
                    self.get_or_compute_field_type(i, old_details.location(), next_representation);
                // If the |new_elements_kind| is still transitionable then the old map's
                // elements kind is also transitionable and therefore the old descriptors
                // array must already have generalized field type.
                check_implies!(self.is_transitionable_fast_elements_kind, Map::is_most_general_field_type(next_representation, next_field_type.deref_field_type()), c"is_transitionable_fast_elements_kind_ implies Map::IsMostGeneralFieldType(next_representation, *next_field_type)");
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
                    *d.m() = Descriptor::data_field(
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
                        wrapped_type.p(),
                    );
                } else {
                    // TODO(ishell): mutable accessors are not implemented yet.
                    unimplemented!();
                }
                current_field_index = current_field_index.wrapping_add(d.get_details().field_width_in_words());
                new_descriptors.set(i, d);
            } else {
                rt::dcheck!(matches!(next_location, PropertyLocation::Descriptor));
                rt::dcheck!(matches!(next_constness, PropertyConstness::Const));
                let value = DirectHandle::<Object, Handle<Object>>::with_object_object(self.get_value(i), self.isolate);
                rt::local!(d = Descriptor::construct());
                if matches!(next_kind, PropertyKind::Data) {
                    *d.m() = Descriptor::data_constant(key, value, next_attributes);
                } else {
                    rt::dcheck!(matches!(next_kind, PropertyKind::Accessor));
                    *d.m() = Descriptor::accessor_constant(key, value, next_attributes);
                }
                new_descriptors.set(i, d);
            }
            begin_3.inc();
        }
        new_descriptors.sort();
        new_descriptors
    }

    /// Step 4.
    /// - Walk the tree again starting from the root towards |target_map|. Stop at
    ///   |split_map|, the first map whose descriptor array does not match the
    ///   merged descriptor array.
    pub unsafe fn find_split_map(&self, descriptors: DirectHandle<DescriptorArray>) -> DirectHandle<Map> {
        let root_nof = self.root_map.number_of_own_descriptors();
        let mut current = self.root_map.deref();
        let range = InternalIndexRange::with_max(root_nof as usize, self.old_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            let name = descriptors.get_key(i);
            let details = descriptors.get_details(i);
            let next = Ptr::to(&mut TransitionsAccessor::new(self.isolate, current, false)).search_transition(
                name,
                details.kind(),
                details.attributes(),
            );
            if next.base.is_null() {
                break;
            }
            let next_descriptors = next.instance_descriptors();
            let next_details = next_descriptors.get_details(i);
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
                let next_field_type = next_descriptors.get_field_type(i);
                if !FieldType::now_is(descriptors.get_field_type(i), next_field_type) {
                    break;
                }
            } else if !equal_immutable_values(descriptors.get_strong_value(i), next_descriptors.get_strong_value(i)) {
                break;
            }
            current = next;
            begin.inc();
        }
        direct_handle_tagged(current, self.isolate)
    }

    /// Step 5.
    /// - If |target_map| == |split_map|, |target_map| is in the expected state.
    ///   Return it.
    /// - Otherwise, invalidate the outdated transition target from |target_map|,
    ///   and replace its transition tree with a new branch for the updated
    ///   descriptors.
    pub unsafe fn construct_new_map(&self) -> MapUpdaterState {
        let new_descriptors = self.build_descriptor_array();
        let split_map = self.find_split_map(new_descriptors);
        let split_nof = split_map.number_of_own_descriptors();
        if self.old_nof == split_nof {
            check!(self.has_integrity_level_transition, c"has_integrity_level_transition_");
            self.m().state = MapUpdaterState::AtIntegrityLevelSource;
            return self.state;
        }
        let split_index = InternalIndex::new(split_nof as usize);
        let split_details = self.get_details(split_index);
        // Invalidate a transition target at |key|.
        let maybe_transition = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
            self.isolate,
            split_map,
            self.get_key(split_index),
            split_details.kind(),
            split_details.attributes(),
        ));
        if !maybe_transition.is_null() {
            maybe_transition.to_handle_checked().deprecate_transition_tree(self.isolate);
        }
        // If |maybe_transition| is not nullptr then the transition array already
        // contains entry for given descriptor. This means that the transition
        // could be inserted regardless of whether transitions array is full or not.
        if maybe_transition.is_null() && !TransitionsAccessor::can_have_more_transitions(self.isolate, split_map) {
            return self.normalize(c"Normalize_CantHaveMoreTransitions".p());
        }
        self.old_map.notify_leaf_map_layout_change(self.isolate);
        if V8_FLAGS.trace_generalization.to_value() && self.modified_descriptor.is_found() {
            let old_details = self.old_descriptors.get_details(self.modified_descriptor);
            let new_details = new_descriptors.get_details(self.modified_descriptor);
            let mut old_field_type = MaybeDirectHandle::<FieldType>::new();
            let mut new_field_type = MaybeDirectHandle::<FieldType>::new();
            let mut old_value = MaybeDirectHandle::<Object>::new();
            let mut new_value = MaybeDirectHandle::<Object>::new();
            if matches!(old_details.location(), PropertyLocation::Field) {
                old_field_type =
                    MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<FieldType, _, Handle_2<FieldType>>(
                        self.old_descriptors.get_field_type(self.modified_descriptor),
                        self.isolate,
                    ));
            } else {
                old_value = MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
                    self.old_descriptors.get_strong_value(self.modified_descriptor),
                    self.isolate,
                ));
            }
            if matches!(new_details.location(), PropertyLocation::Field) {
                new_field_type =
                    MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<FieldType, _, Handle_2<FieldType>>(
                        new_descriptors.get_field_type(self.modified_descriptor),
                        self.isolate,
                    ));
            } else {
                new_value = MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Object, _, Handle<Object>>(
                    new_descriptors.get_strong_value(self.modified_descriptor),
                    self.isolate,
                ));
            }
            print_generalization(
                self.isolate,
                self.old_map,
                *stdout.p(),
                Ptr::new(rt::EMPTY.as_ptr()),
                self.modified_descriptor,
                split_nof,
                self.old_nof,
                matches!(old_details.location(), PropertyLocation::Descriptor)
                    && matches!(self.new_location, PropertyLocation::Field),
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
        let new_map = Map::add_missing_transitions(self.isolate, split_map, new_descriptors);
        let had_any_enum_cache =
            *Ptr::to(&mut split_map.instance_descriptors().enum_cache().keys().ulength()).value_move() > 0
                || *Ptr::to(&mut self.old_descriptors.enum_cache().keys().ulength()).value_move() > 0;
        // Deprecated part of the transition tree is no longer reachable, so replace
        // current instance descriptors in the "survived" part of the tree with
        // the new descriptors to maintain descriptors sharing invariant.
        split_map.replace_descriptors(self.isolate, new_descriptors.deref());
        // If the old descriptors had an enum cache (or if {split_map}'s descriptors
        // had one), make sure the new ones do too.
        if had_any_enum_cache && new_map.number_of_enumerable_properties() > 0 {
            FastKeyAccumulator::initialize_fast_property_enum_cache(
                self.isolate,
                DirectHandle::from_handle(new_map),
                new_map.number_of_enumerable_properties(),
                AllocationType::Old,
            );
        }
        if self.has_integrity_level_transition {
            self.m().target_map = new_map;
            self.m().state = MapUpdaterState::AtIntegrityLevelSource;
        } else {
            self.m().result_map = new_map;
            self.m().state = MapUpdaterState::End;
        }
        // Done.
        self.state
    }

    /// Step 6.
    /// - If the |old_map| had integrity level transition, create the new map
    ///   for it.
    pub unsafe fn construct_new_map_with_integrity_level_transition(&self) -> MapUpdaterState {
        rt::dcheck!(matches!(self.state, MapUpdaterState::AtIntegrityLevelSource));
        if !TransitionsAccessor::can_have_more_transitions(self.isolate, DirectHandle::from_handle(self.target_map)) {
            return self.normalize(c"Normalize_CantHaveMoreTransitions".p());
        }
        self.m().result_map = Map::copy_for_prevent_extensions(
            self.isolate,
            DirectHandle::from_handle(self.target_map),
            self.integrity_level,
            self.integrity_level_symbol,
            c"CopyForPreventExtensions".p(),
            matches!(self.old_map.elements_kind(), ElementsKind::DICTIONARY_ELEMENTS),
        );
        // DCHECK_IMPLIES(old_map->elements_kind() == DICTIONARY_ELEMENTS, result_map->elements_kind() ==
        //     DICTIONARY_ELEMENTS);
        self.m().state = MapUpdaterState::End;
        self.state
    }
}

pub unsafe fn print_reconfiguration(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    file: Ptr<IOFILE>,
    modify_index: InternalIndex,
    kind: PropertyKind,
    attributes: PropertyAttributes,
) {
    rt::object!(os = OFStream::construct(file));
    print_str(os.cast(), c"[reconfiguring]".p());
    let name = map.instance_descriptors().get_key(modify_index);
    if is_string_heap_object(name.base) {
        cast::<String, Name, _, Tagged<String>>(name).print_on(file);
    } else {
        print_str(
            print_str(os.cast(), c"{symbol ".p()).shl_void(Ptr::new(name.base.base.ptr() as *mut rt::c_void)),
            c"}".p(),
        );
    }
    print_str(
        print_str(
            print_str(os.cast(), c": ".p()),
            if matches!(kind, PropertyKind::Data) { c"kData".p() } else { c"ACCESSORS".p() },
        ),
        c", attrs: ".p(),
    );
    print_str(print_property_attributes(os.cast(), attributes.p()), c" [".p());
    JavaScriptFrame::print_top(isolate, file, false, true);
    print_str(os.cast(), c"]\n".p());
}

impl MapUpdater {
    pub unsafe fn reconfigure_existing_property(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        descriptor: InternalIndex,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
    ) -> Handle_2<Map> {
        // Dictionaries have to be reconfigured in-place.
        // DCHECK(!map->is_dictionary_map());
        rt::dcheck!(matches!(kind, PropertyKind::Data)); // Only Data case is supported so far.
        if !is_map_heap_object(map.get_back_pointer()) {
            // There is no benefit from reconstructing transition tree for maps without
            // back pointers, normalize and try to hit the map cache instead.
            return Map::normalize(
                isolate,
                map,
                PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
                c"Normalize_AttributesMismatchProtoMap".p(),
            );
        }
        if V8_FLAGS.trace_generalization.to_value() {
            print_reconfiguration(isolate, map, *stdout.p(), descriptor, kind, attributes);
        }
        rt::local!(t = Self::construct(isolate, map));
        t.reconfigure_to_data_field(
            descriptor,
            attributes,
            constness,
            Representation::none(),
            FieldType::none_with_isolate(isolate),
        )
    }

    /// Update field type of the given descriptor to new representation and new
    /// type. The type must be prepared for storing in descriptor array:
    /// it must be either a simple type or a map wrapped in a weak cell.
    pub unsafe fn update_field_type(
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        descriptor: InternalIndex,
        name: DirectHandle<Name>,
        new_constness: PropertyConstness,
        new_representation: Representation,
        new_type: DirectHandle<FieldType>,
    ) {
        check!(AllowJSObjectModification::is_allowed(isolate), c"AllowJSObjectModification::IsAllowed(isolate)");
        // We store raw pointers in the queue, so no allocations are allowed.
        let mut no_gc = DisallowGarbageCollection::new();
        let mut details = map.instance_descriptors().get_details(descriptor);
        if !matches!(details.location(), PropertyLocation::Field) {
            return;
        }
        let _cmp = matches!(details.kind(), PropertyKind::Data);
        rt::check!(_cmp, v8_fatal, c"PropertyKind::kData == details.kind()");
        if new_constness != details.constness() && map.is_prototype_map() {
            JSObject::invalidate_prototype_chains(map.deref());
        }
        // Use SmallVector with an index cursor for BFS traversal instead of
        // std::queue (backed by std::deque) to avoid a 4 KiB heap allocation for
        // typical transition trees.
        rt::object!(SmallVector<Tagged<Map>, 64>, backlog = <SmallVector<Tagged<Map>, 64>>::construct());
        backlog.push_back(map.deref());
        rt::object!(SmallVector<Tagged<Map>, 16>, sidestep_transition = <SmallVector<Tagged<Map>, 16>>::construct());
        let mut i: usize = 0;
        while i < backlog.size() {
            let current = *backlog.index_mut(i);
            i += 1;
            let transitions = TransitionsAccessor::new(isolate, current, false);
            transitions.for_each_transition_disallow_garbage_collection(
                no_gc.p(),
                move |target: Tagged<Map>| {
                    backlog.push_back(target);
                },
                move |target: TaggedObject| {
                    if !target.is_smi() && !cast::<Map, Object, _, Tagged<Map>>(target).is_deprecated() {
                        sidestep_transition.push_back(cast::<Map, Object, _, Tagged<Map>>(target));
                    }
                },
            );
            let descriptors = current.instance_descriptors();
            details = descriptors.get_details(descriptor);
            // It is allowed to change representation here only from None
            // to something or from Smi or HeapObject to Tagged.
            check!(details.representation().equals(new_representation) || details.representation().can_be_in_place_changed_to(new_representation), c"details.representation().Equals(new_representation) || details.representation().CanBeInPlaceChangedTo(new_representation)");
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if new_constness == details.constness()
                && new_representation.equals(details.representation())
                && FieldType::equals(descriptors.get_field_type(descriptor), new_type.deref_field_type())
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
                wrapped_type.p(),
            );
            // DCHECK_EQ(descriptors->GetKey(descriptor), *d.key);
            descriptors.replace(descriptor, d.p());
        }
        for current in rt::values(sidestep_transition.begin_mut(), sidestep_transition.end_mut()) {
            let descriptors = current.instance_descriptors();
            details = descriptors.get_details(descriptor);
            // Through side-steps we can reach transition trees which are already more
            // generalized. Ensure we don't re-concretize them.
            let cur_new_constness = generalize_constness(new_constness, details.constness());
            let cur_new_representation = new_representation.generalize(details.representation());
            let cur_new_type = generalize_field_type(
                details.representation(),
                direct_handle_tagged(descriptors.get_field_type(descriptor), isolate),
                cur_new_representation,
                new_type,
                isolate,
            );
            check!(
                new_representation.fits_into(cur_new_representation),
                c"new_representation.fits_into(cur_new_representation)"
            );
            // Skip if we already updated the shared descriptor or the target was more
            // general in the first place.
            if cur_new_constness != details.constness()
                || !cur_new_representation.equals(details.representation())
                || !FieldType::equals(descriptors.get_field_type(descriptor), cur_new_type.deref_field_type())
            {
                Self::generalize_field_isolate(
                    isolate,
                    direct_handle_tagged(current, isolate),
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
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        modify_index: InternalIndex,
        mut new_constness: PropertyConstness,
        new_representation: Representation,
        mut new_field_type: DirectHandle<FieldType>,
    ) {
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        // Check if we actually need to generalize the field type at all.
        let old_descriptors = <DirectHandle<DescriptorArray>>::with_object(map.instance_descriptors(), isolate);
        let old_details = old_descriptors.get_details(modify_index);
        let old_constness = old_details.constness();
        let old_representation = old_details.representation();
        let old_field_type =
            <DirectHandle<FieldType>>::with_object_field_type(old_descriptors.get_field_type(modify_index), isolate);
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
        let field_owner = <DirectHandle<Map>>::with_object(map.find_field_owner(modify_index), isolate);
        let descriptors = <DirectHandle<DescriptorArray>>::with_object(field_owner.instance_descriptors(), isolate);
        // DCHECK_EQ(*old_field_type, descriptors->get_field_type(modify_index));
        new_field_type =
            generalize_field_type(old_representation, old_field_type, new_representation, new_field_type, isolate);
        new_constness = generalize_constness(old_constness, new_constness);
        let details = descriptors.get_details(modify_index);
        let name = <DirectHandle<Name>>::with_object(descriptors.get_key(modify_index), isolate);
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
        let dep_groups = Flags::<u32, u32, u32>::new();
        if new_constness != old_constness {
            dep_groups.bitor_assign(DependentCode::FIELD_CONST_GROUP);
        }
        if !FieldType::equals(new_field_type.deref_field_type(), old_field_type.deref_field_type()) {
            dep_groups.bitor_assign(DependentCode::FIELD_TYPE_GROUP);
        }
        if !new_representation.equals(old_representation) {
            dep_groups.bitor_assign(DependentCode::FIELD_REPRESENTATION_GROUP);
        }
        DependentCode::deoptimize_dependency_groups_tagged_map(isolate, field_owner.deref(), dep_groups);
        if V8_FLAGS.trace_generalization.to_value() {
            print_generalization(
                isolate,
                map,
                *stdout.p(),
                c"field type generalization".p(),
                modify_index,
                map.number_of_own_descriptors(),
                map.number_of_own_descriptors(),
                false,
                details.representation(),
                descriptors.get_details(modify_index).representation(),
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
