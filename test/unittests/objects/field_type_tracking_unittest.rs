// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/field-type-tracking-unittest.cc

use std::ptr;
use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::isnan_f64;
use crate::lib::memory::{
    UniquePtrFieldTypeTrackingTestCheckFitsRepresentationPredicateTest,
    UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest,
    UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest,
    UniquePtrFieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest,
    UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest,
    UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest,
    UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest,
    UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToSmiTest,
    UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest,
    UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest, UniquePtrFieldTypeTrackingTestHoleyHeapNumberTest,
    UniquePtrFieldTypeTrackingTestNormalizeToMigrationTargetTest,
    UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest,
    UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest,
    UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest,
    UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest,
    UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest,
    UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest,
    UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest,
    UniquePtrFieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest,
    UniquePtrFieldTypeTrackingTestRepresentationPredicatesAreInSyncTest,
    UniquePtrFieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest,
    UniquePtrFieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest,
    UniquePtrFieldTypeTrackingTestStoreToConstantFieldReflectSetTest,
    UniquePtrFieldTypeTrackingTestStoreToConstantFieldStoreICTest,
    UniquePtrFieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest,
    UniquePtrFieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest,
    UniquePtrFieldTypeTrackingTestTransitionDataConstantToDataFieldTest,
    UniquePtrFieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest,
    UniquePtrFieldTypeTrackingTestTransitionDataFieldToDataFieldTest, allocator, make_unique,
};
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    check, check_eq, check_eq_5, check_lt, check_ne, check_ne_2, cmp_eq_impl_4, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, arraysize_2, bit_cast};
use crate::src::base::vector::vector_of_2;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::{
    AllocationType, ConcurrencyMode, DONT_ADAPT, HOLE_NAN_INT64, NewJSObjectType, StoreOrigin,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{CodeBuilder, JSFunctionBuilder};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{ElementsKind, is_transitionable_fast_elements_kind};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{is_accessor_pair, is_heap_number, is_js_object, is_uninitialized_heap_number};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{Map, is_normalized_map_cache};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{
    Brief, Object, PropertyNormalizationMode, TransitionFlag, WriteBarrierMode, print_brief,
};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object, is_uninitialized_hole_object};
use crate::src::objects::ordered_hash_table::OrderedHashMap;
use crate::src::objects::property::{Descriptor, print_property_attributes};
use crate::src::objects::property_details::{
    FROZEN, NONE, PropertyAttributes, PropertyConstness, PropertyKind, PropertyLocation, READ_ONLY, Representation,
    RepresentationKind, SEALED, is_generalizable_to_property_constness,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_field_type_tracking_test;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext, make_name};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

// TODO(ishell): fix this once TransitionToPrototype stops generalizing
// all field representations (similar to crbug/448711 where elements kind
// and observed transitions caused generalization of all fields).

/// TODO(ishell): fix this once transition_to_accessor_property is able to always
/// keep map in fast mode.
pub const IS_ACCESSOR_FIELD_SUPPORTED: bool = false;

/// Number of properties used in the tests.
pub const PROP_COUNT: i32 = 7;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChangeAlertMechanism {
    Deprecation,
    FieldOwnerDependency,
    NoAlert,
}

//
// Helper functions.

pub unsafe fn create_accessor_pair(
    isolate: Ptr<Isolate>,
    with_getter: bool,
    with_setter: bool,
) -> Handle_2<AccessorPair> {
    let factory = isolate.factory();
    let pair = factory.new_accessor_pair();
    let empty_string = <DirectHandle<String>>::from_handle_internalized_string(factory.empty_string());
    if with_getter {
        let func = <DirectHandle<JSFunction>>::from_handle(factory.new_function_for_testing(empty_string));
        pair.set_getter(TaggedObject::from_tagged_impl(func.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    if with_setter {
        let func = <DirectHandle<JSFunction>>::from_handle(factory.new_function_for_testing(empty_string));
        pair.set_setter(TaggedObject::from_tagged_impl(func.deref().base.base), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
    pair
}

/// Check cached migration target map after Map::Update() and Map::try_update()
pub unsafe fn check_migration_target(isolate: Ptr<Isolate>, old_map: Tagged<Map>, new_map: Tagged<Map>) {
    let target = Ptr::to(&mut TransitionsAccessor::new(isolate, old_map, false)).get_migration_target();
    if target.base.is_null() {
        return;
    }
    check_eq_5!(new_map, target, c"new_map == target");
    let _cmp = cmp_eq_impl_4(
        Ptr::to(&mut MapUpdater::try_update_no_lock(isolate, old_map, ConcurrencyMode::Synchronous)),
        target.p(),
    );
    rt::check!(
        _cmp,
        v8_fatal,
        c"MapUpdater::TryUpdateNoLock(isolate, old_map, ConcurrencyMode::kSynchronous) == target"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expectations {
    pub isolate: Ptr<Isolate>,
    pub elements_kind: ElementsKind,
    pub kinds: [PropertyKind; Expectations::MAX_PROPERTIES as usize],
    pub locations: [PropertyLocation; Expectations::MAX_PROPERTIES as usize],
    pub constnesses: [PropertyConstness; Expectations::MAX_PROPERTIES as usize],
    pub attributes: [PropertyAttributes; Expectations::MAX_PROPERTIES as usize],
    pub representations: [Representation; Expectations::MAX_PROPERTIES as usize],
    /// FieldType for kField, value for DATA_CONSTANT and getter for
    /// ACCESSOR_CONSTANT.
    pub values: [DirectHandle<Object, Handle<Object>>; Expectations::MAX_PROPERTIES as usize],
    /// Setter for ACCESSOR_CONSTANT.
    pub setter_values: [DirectHandle<Object, Handle<Object>>; Expectations::MAX_PROPERTIES as usize],
    pub number_of_properties: i32,
}

impl Expectations {
    pub const MAX_PROPERTIES: i32 = 10;

    #[inline]
    pub unsafe fn construct_with_elements_kind(&self, isolate: Ptr<Isolate>, elements_kind: ElementsKind) {
        self.m().isolate = isolate;
        self.m().elements_kind = elements_kind;
        rt::construct_array(
            self.representations.p().cast::<Representation>(),
            rt::len(self.representations.p()),
            |e_1| *e_1.m() = Representation::new(),
        );
        rt::construct_array(
            self.values.p().cast::<DirectHandle<Object, Handle<Object>>>(),
            rt::len(self.values.p()),
            |e_2| *e_2.m() = DirectHandle::<Object, Handle<Object>>::new(),
        );
        rt::construct_array(
            self.setter_values.p().cast::<DirectHandle<Object, Handle<Object>>>(),
            rt::len(self.setter_values.p()),
            |e_3| *e_3.m() = DirectHandle::<Object, Handle<Object>>::new(),
        );
        self.m().number_of_properties = 0;
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.construct_with_elements_kind(isolate, isolate.object_function().initial_map().elements_kind());
    }

    #[inline]
    pub unsafe fn init(
        &self,
        index: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        location: PropertyLocation,
        mut representation: Representation,
        mut value: DirectHandle<Object, Handle<Object>>,
    ) {
        check!(index < Self::MAX_PROPERTIES, c"index < MAX_PROPERTIES");
        *self.kinds.p().cast::<PropertyKind>().offset(index as isize).m() = kind;
        *self.locations.p().cast::<PropertyLocation>().offset(index as isize).m() = location;
        if matches!(kind, PropertyKind::Data)
            && matches!(location, PropertyLocation::Field)
            && is_transitionable_fast_elements_kind(self.elements_kind)
        {
            // Maps with transitionable elements kinds must have the most general
            // field type.
            value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(FieldType::any_with_isolate(
                self.isolate,
            ));
            representation = Representation::tagged();
        }
        *self.constnesses.p().cast::<PropertyConstness>().offset(index as isize).m() = constness;
        *self.attributes.p().cast::<PropertyAttributes>().offset(index as isize).m() = attributes;
        *self.representations.p().cast::<Representation>().offset(index as isize).m() = representation;
        *self.values.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(index as isize).m() = value;
    }

    #[inline]
    pub unsafe fn print(&self) {
        rt::object!(os = StdoutStream::construct());
        print_str(print_str(os.cast(), c"Expectations: #".p()).shl_i32(self.number_of_properties), c"\n".p());
        let mut i: i32 = 0;
        while i < self.number_of_properties {
            print_str(print_str(os.cast(), c" ".p()).shl_i32(i), c": ".p());
            print_str(os.cast(), c"Descriptor @ ".p());
            if matches!(*self.kinds.p().cast::<PropertyKind>().offset(i as isize), PropertyKind::Data) {
                FieldType::print_to(
                    cast::<FieldType, Object, _, _>(
                        (*self.values.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(i as isize))
                            .deref_object(),
                    ),
                    os.cast(),
                );
            } else {
                // Accessor
                print_str(
                    print_brief(
                        print_str(
                            print_brief(
                                print_str(os.cast(), c"(get: ".p()),
                                Ptr::to(&mut Brief::new(
                                    (*self
                                        .values
                                        .p()
                                        .cast::<DirectHandle<Object, Handle<Object>>>()
                                        .offset(i as isize))
                                    .deref_object()
                                    .base,
                                )),
                            ),
                            c", set: ".p(),
                        ),
                        Ptr::to(&mut Brief::new(
                            (*self.setter_values.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(i as isize))
                                .deref_object()
                                .base,
                        )),
                    ),
                    c") ".p(),
                );
            }
            print_str(os.cast(), c" (".p());
            if matches!(*self.constnesses.p().cast::<PropertyConstness>().offset(i as isize), PropertyConstness::Const)
            {
                print_str(os.cast(), c"const ".p());
            }
            print_str(
                os.cast(),
                if matches!(*self.kinds.p().cast::<PropertyKind>().offset(i as isize), PropertyKind::Data) {
                    c"data ".p()
                } else {
                    c"accessor ".p()
                },
            );
            if matches!(*self.locations.p().cast::<PropertyLocation>().offset(i as isize), PropertyLocation::Field) {
                print_str(
                    print_str(print_str(os.cast(), c"field".p()), c": ".p()),
                    self.representations.p().cast::<Representation>().offset(i as isize).mnemonic(),
                );
            } else {
                print_str(os.cast(), c"descriptor".p());
            }
            print_str(
                print_property_attributes(
                    print_str(os.cast(), c", attrs: ".p()),
                    self.attributes.p().cast::<PropertyAttributes>().offset(i as isize),
                ),
                c")\n".p(),
            );
            i += 1;
        }
        print_str(os.cast(), c"\n".p());
    }

    #[inline]
    pub unsafe fn set_elements_kind(&self, elements_kind: ElementsKind) { self.m().elements_kind = elements_kind; }

    #[inline]
    pub unsafe fn set_data_field_property_attributes(
        &self,
        index: i32,
        attrs: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        self.init(
            index,
            PropertyKind::Data,
            attrs,
            constness,
            PropertyLocation::Field,
            representation,
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(field_type),
        );
    }

    #[inline]
    pub unsafe fn set_data_field(
        &self,
        index: i32,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        self.set_data_field_property_attributes(
            index,
            *self.attributes.p().cast::<PropertyAttributes>().offset(index as isize),
            constness,
            representation,
            field_type,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_field_with_attrs(&self, index: i32, attrs: PropertyAttributes) {
        self.init(
            index,
            PropertyKind::Accessor,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Descriptor,
            Representation::tagged(),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(FieldType::any_with_isolate(
                self.isolate,
            )),
        );
    }

    #[inline]
    pub unsafe fn set_accessor_field(&self, index: i32) {
        self.set_accessor_field_with_attrs(
            index,
            *self.attributes.p().cast::<PropertyAttributes>().offset(index as isize),
        );
    }

    #[inline]
    pub unsafe fn set_data_constant(&self, index: i32, attrs: PropertyAttributes, value: DirectHandle<JSFunction>) {
        let field_type = <DirectHandle<FieldType>>::with_object_field_type(FieldType::class(value.map()), self.isolate);
        self.init(
            index,
            PropertyKind::Data,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Field,
            Representation::heap_object(),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_field_type(field_type),
        );
    }

    #[inline]
    pub unsafe fn set_accessor_constant_property_attributes_object(
        &self,
        index: i32,
        attrs: PropertyAttributes,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
    ) {
        self.init(
            index,
            PropertyKind::Accessor,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Descriptor,
            Representation::tagged(),
            getter,
        );
        *self.setter_values.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(index as isize).m() = setter;
    }

    #[inline]
    pub unsafe fn set_accessor_constant_property_attributes(
        &self,
        index: i32,
        attrs: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) {
        let getter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.getter(), self.isolate);
        let setter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.setter(), self.isolate);
        self.set_accessor_constant_property_attributes_object(index, attrs, getter, setter);
    }

    #[inline]
    pub unsafe fn set_accessor_constant_object(
        &self,
        index: i32,
        getter: DirectHandle<Object, Handle<Object>>,
        setter: DirectHandle<Object, Handle<Object>>,
    ) {
        self.set_accessor_constant_property_attributes_object(
            index,
            *self.attributes.p().cast::<PropertyAttributes>().offset(index as isize),
            getter,
            setter,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_constant(&self, index: i32, pair: DirectHandle<AccessorPair>) {
        let getter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.getter(), self.isolate);
        let setter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.setter(), self.isolate);
        self.set_accessor_constant_object(index, getter, setter);
    }

    #[inline]
    pub unsafe fn check_descriptor_array(
        &self,
        descriptors: Tagged<DescriptorArray>,
        descriptor: InternalIndex,
    ) -> bool {
        let details = descriptors.get_details(descriptor);
        if details.kind() != *self.kinds.p().cast::<PropertyKind>().offset(descriptor.as_int() as isize) {
            return false;
        }
        if details.location() != *self.locations.p().cast::<PropertyLocation>().offset(descriptor.as_int() as isize) {
            return false;
        }
        if details.constness() != *self.constnesses.p().cast::<PropertyConstness>().offset(descriptor.as_int() as isize)
        {
            return false;
        }
        let expected_attributes =
            *self.attributes.p().cast::<PropertyAttributes>().offset(descriptor.as_int() as isize);
        if details.attributes() != expected_attributes {
            return false;
        }
        let expected_representation =
            *self.representations.p().cast::<Representation>().offset(descriptor.as_int() as isize);
        if !details.representation().equals(expected_representation) {
            return false;
        }
        let expected_value =
            (*self.values.p().cast::<DirectHandle<Object, Handle<Object>>>().offset(descriptor.as_int() as isize))
                .deref_object();
        if matches!(details.location(), PropertyLocation::Field) {
            if matches!(details.kind(), PropertyKind::Data) {
                let type_ = descriptors.get_field_type(descriptor);
                cast::<FieldType, Object, _, Tagged<FieldType, TaggedObject>>(expected_value).base.eq(type_.base.base)
            } else {
                // Accessor
                unreachable!()
            }
        } else {
            let _cmp = matches!(details.kind(), PropertyKind::Accessor);
            rt::check!(_cmp, v8_fatal, c"PropertyKind::kAccessor == details.kind()");
            let value = descriptors.get_strong_value(descriptor);
            if value.eq(expected_value.base) {
                return true;
            }
            if !is_accessor_pair(value) {
                return false;
            }
            let pair = cast::<AccessorPair, Object, _, Tagged<AccessorPair>>(value);
            pair.equals(
                expected_value,
                (*self
                    .setter_values
                    .p()
                    .cast::<DirectHandle<Object, Handle<Object>>>()
                    .offset(descriptor.as_int() as isize))
                .deref_object(),
            )
        }
    }

    #[inline]
    pub unsafe fn check_with_expected_nof(&self, map: Tagged<Map>, expected_nof: i32) -> bool {
        check_eq!(self.elements_kind, map.elements_kind(), c"elements_kind_ == map->elements_kind()");
        check!(self.number_of_properties <= Self::MAX_PROPERTIES, c"number_of_properties_ <= MAX_PROPERTIES");
        check_eq!(expected_nof, map.number_of_own_descriptors(), c"expected_nof == map->NumberOfOwnDescriptors()");
        check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
        let descriptors = map.instance_descriptors();
        check!(expected_nof <= self.number_of_properties, c"expected_nof <= number_of_properties_");
        let range = InternalIndexRange::new(expected_nof as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if !self.check_descriptor_array(descriptors, i) {
                self.print();
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn check(&self, map: Tagged<Map>) -> bool {
        self.check_with_expected_nof(map, self.number_of_properties)
    }

    #[inline]
    pub unsafe fn check_normalized(&self, map: Tagged<Map>) -> bool {
        check!(map.is_dictionary_map(), c"map->is_dictionary_map()");
        check_eq!(self.elements_kind, map.elements_kind(), c"elements_kind_ == map->elements_kind()");
        // TODO(leszeks): Iterate over the key/value pairs of the map and compare
        // them against the expected fields.
        true
    }

    //
    // Helper methods for initializing expectations and adding properties to
    // given |map|.

    #[inline]
    pub unsafe fn as_elements_kind(&self, mut map: Handle_2<Map>, elements_kind: ElementsKind) -> Handle_2<Map> {
        self.m().elements_kind = elements_kind;
        map = Map::as_elements_kind(self.isolate, DirectHandle::from_handle(map), elements_kind);
        check_eq!(self.elements_kind, map.elements_kind(), c"elements_kind_ == map->elements_kind()");
        map
    }

    #[inline]
    pub unsafe fn change_attributes_for_all_properties(&self, attributes: PropertyAttributes) {
        let mut i: i32 = 0;
        while i < self.number_of_properties {
            *self.attributes.p().cast::<PropertyAttributes>().offset(i as isize).m() = attributes;
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn add_data_field(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) -> Handle_2<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_data_field_property_attributes(property_index, attributes, constness, representation, field_type);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        Map::copy_with_field(
            self.isolate,
            map,
            DirectHandle::from_direct_handle(name),
            field_type,
            attributes,
            constness,
            representation,
            TransitionFlag::INSERT_TRANSITION,
        )
        .to_handle_checked()
    }

    #[inline]
    pub unsafe fn add_data_constant(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_data_constant(property_index, attributes, value);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        DirectHandle::from_handle(
            Map::copy_with_constant(
                self.isolate,
                map,
                DirectHandle::from_direct_handle(name),
                DirectHandle::from_direct_handle_js_function(value),
                attributes,
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked(),
        )
    }

    #[inline]
    pub unsafe fn transition_to_data_field(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        value: DirectHandle<Object, Handle<Object>>,
    ) -> DirectHandle<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_data_field_property_attributes(property_index, attributes, constness, representation, heap_type);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        Map::transition_to_data_property(
            self.isolate,
            map,
            DirectHandle::from_direct_handle(name),
            value,
            attributes,
            constness,
            StoreOrigin::Named,
        )
    }

    #[inline]
    pub unsafe fn transition_to_data_constant(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_data_constant(property_index, attributes, value);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        Map::transition_to_data_property(
            self.isolate,
            map,
            DirectHandle::from_direct_handle(name),
            DirectHandle::from_direct_handle_js_function(value),
            attributes,
            PropertyConstness::Const,
            StoreOrigin::Named,
        )
    }

    #[inline]
    pub unsafe fn follow_data_transition(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
    ) -> DirectHandle<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_data_field_property_attributes(property_index, attributes, constness, representation, heap_type);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        let target = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
            self.isolate,
            map,
            Tagged::from_tagged(name.deref()),
            PropertyKind::Data,
            attributes,
        ));
        check!(!target.is_null(), c"!target.is_null()");
        target.to_handle_checked()
    }

    #[inline]
    pub unsafe fn add_accessor_constant(
        &self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> Handle_2<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_accessor_constant_property_attributes(property_index, attributes, pair);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        let mut d = Descriptor::accessor_constant(
            DirectHandle::from_direct_handle(name),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_accessor_pair(pair),
            attributes,
        );
        Map::copy_insert_descriptor(self.isolate, map, d.p(), TransitionFlag::INSERT_TRANSITION)
    }

    #[inline]
    pub unsafe fn transition_to_accessor_constant(
        &self,
        mut map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> DirectHandle<Map> {
        check_eq!(
            self.number_of_properties,
            map.number_of_own_descriptors(),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = self.number_of_properties;
        self.m().number_of_properties = property_index.wrapping_add(1);
        self.set_accessor_constant_property_attributes(property_index, attributes, pair);
        let name = make_name(self.isolate, c"prop".p(), property_index);
        let getter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.getter(), self.isolate);
        let setter = DirectHandle::<Object, Handle<Object>>::with_object_object(pair.setter(), self.isolate);
        let descriptor =
            map.instance_descriptors().search_with_cache(self.isolate, Tagged::from_tagged(name.deref()), map.deref());
        map = Map::transition_to_accessor_property(
            self.isolate,
            map,
            DirectHandle::from_direct_handle(name),
            descriptor,
            getter,
            setter,
            attributes,
        );
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest {
    pub base: TestWithNativeContext,
}

rt::derives!(FieldTypeTrackingTest, base: TestWithNativeContext);

impl FieldTypeTrackingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }

    #[inline]
    pub unsafe fn call(
        &self,
        function: DirectHandle<JSFunction>,
        args: Handle_2<JSObject>,
        args_2: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut arguments: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_js_object(args),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
        ];
        MaybeDirectHandle::from_maybe_handle(Execution::call(
            TestWithIsolate::i_isolate(self),
            DirectHandle::from_direct_handle_js_function(function),
            DirectHandle::from_handle_undefined(TestWithIsolate::i_isolate(self).factory().undefined_value()),
            vector_of_2(arguments.p()).to_vector(),
        ))
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field(
        &self,
        store_func_source: Ptr<i8>,
        value1: Handle<Object>,
        value2: Handle<Object>,
        expected_rep: Representation,
        expected_constness: PropertyConstness,
        store_repetitions: i32,
    ) {
        let isolate = TestWithIsolate::i_isolate(self);
        self.run_js(store_func_source);
        let store_func = TestWithIsolate::get_global_isolate(isolate, c"store".p());
        let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 4));
        // Store value1 to obj1 and check that it got property with expected
        // representation and constness.
        let obj1 = isolate.factory().new_js_object_from_map(
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        for _ in 0..store_repetitions {
            self.call(store_func, obj1, value1).check();
        }
        let map = <DirectHandle<Map>>::with_object(obj1.map(), isolate);
        check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_eq!(1, map.number_of_own_descriptors(), c"1 == map->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        check!(
            map.instance_descriptors().get_details(first).representation().equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = matches!(map.instance_descriptors().get_details(first).constness(), PropertyConstness::Const);
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj2 and check that it got same map and property details
        // did not change.
        let obj2 = isolate.factory().new_js_object_from_map(
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        self.call(store_func, obj2, value2).check();
        check_eq_5!(map.deref(), obj2.map(), c"*map == obj2->map()");
        check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_eq!(1, map.number_of_own_descriptors(), c"1 == map->NumberOfOwnDescriptors()");
        check!(
            map.instance_descriptors().get_details(first).representation().equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = matches!(map.instance_descriptors().get_details(first).constness(), PropertyConstness::Const);
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj1 and check that property became mutable.
        self.call(store_func, obj1, value2).check();
        check_eq_5!(map.deref(), obj1.map(), c"*map == obj1->map()");
        check!(!map.is_dictionary_map(), c"!map->is_dictionary_map()");
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_eq!(1, map.number_of_own_descriptors(), c"1 == map->NumberOfOwnDescriptors()");
        check!(
            map.instance_descriptors().get_details(first).representation().equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        check_eq!(
            expected_constness,
            map.instance_descriptors().get_details(first).constness(),
            c"expected_constness == map->instance_descriptors()->GetDetails(first).constness()"
        );
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field_plus_minus_zero(
        &self,
        store_func_source: Ptr<i8>,
        store_repetitions: i32,
    ) {
        let isolate = TestWithIsolate::i_isolate(self);
        self.run_js(store_func_source);
        let minus_zero = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(-0.0));
        let plus_zero = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(0.0));
        // +0 and -0 are treated as not equal upon stores.
        let expected_field_constness = PropertyConstness::Mutable;
        self.test_store_to_constant_field(
            store_func_source,
            minus_zero,
            plus_zero,
            Representation::double(),
            expected_field_constness,
            store_repetitions,
        );
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field_nan(&self, store_func_source: Ptr<i8>, store_repetitions: i32) {
        let isolate = TestWithIsolate::i_isolate(self);
        self.run_js(store_func_source);
        let nan_bits: usize = 0x7FF8000000000001;
        let nan_double1 = bit_cast::<f64, _>(nan_bits.p());
        let nan_double2 = bit_cast::<f64, _>(Ptr::to(&mut (nan_bits | 0x12300)));
        check!(isnan_f64(nan_double1), c"std::isnan(nan_double1)");
        check!(isnan_f64(nan_double2), c"std::isnan(nan_double2)");
        check_ne!(nan_double1, nan_double2, c"nan_double1 != nan_double2");
        check_ne!(
            bit_cast::<usize, _>(nan_double1.p()),
            bit_cast::<usize, _>(nan_double2.p()),
            c"base::bit_cast<uint64_t>(nan_double1) != base::bit_cast<uint64_t>(nan_double2)"
        );
        let nan1 = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(nan_double1));
        let nan2 = Handle::<Object>::from_handle_number(isolate.factory().new_number_young(nan_double2));
        // NaNs with different bit patters are not treated as equal upon stores.
        self.test_store_to_constant_field(
            store_func_source,
            nan1,
            nan2,
            Representation::double(),
            PropertyConstness::Mutable,
            store_repetitions,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTest),
    pub setup: unsafe fn(*mut FieldTypeTrackingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

//
// A set of tests for property reconfiguration that makes new transition tree
// branch.

pub unsafe fn reconfigure_property(
    isolate: Ptr<Isolate>,
    map: DirectHandle<Map>,
    modify_index: InternalIndex,
    new_kind: PropertyKind,
    new_attributes: PropertyAttributes,
    new_representation: Representation,
    new_field_type: DirectHandle<FieldType>,
) -> Handle_2<Map> {
    rt::dcheck!(matches!(new_kind, PropertyKind::Data)); // Only Data case is supported.
    rt::local!(mu = MapUpdater::construct(isolate, map));
    mu.reconfigure_to_data_field(
        modify_index,
        new_attributes,
        PropertyConstness::Const,
        new_representation,
        new_field_type,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let none_type = FieldType::none_with_isolate(isolate);
        let pair = <DirectHandle<AccessorPair>>::from_handle(create_accessor_pair(isolate, true, true));
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        map = <DirectHandle<Map>>::from_handle(expectations.add_accessor_constant(map, NONE, pair));
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check!(map.is_stable(), c"map->is_stable()");
        check!(expectations.check(map.deref()), c"expectations.Check(*map)");
        let first = InternalIndex::new(0);
        let new_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map,
            first,
            PropertyKind::Data,
            NONE,
            Representation::none(),
            none_type,
        ));
        // |map| did not change except marked unstable.
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check!(!map.is_stable(), c"!map->is_stable()");
        check!(expectations.check(map.deref()), c"expectations.Check(*map)");
        // Property kind reconfiguration always makes the field mutable.
        expectations.set_data_field_property_attributes(
            0,
            NONE,
            PropertyConstness::Mutable,
            Representation::none(),
            none_type,
        );
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
        check!(new_map.is_stable(), c"new_map->is_stable()");
        check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
        let new_map2 = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map,
            first,
            PropertyKind::Data,
            NONE,
            Representation::none(),
            none_type,
        ));
        check_eq_5!(new_map.deref(), new_map2.deref(), c"*new_map == *new_map2");
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::zero().base),
            isolate,
        );
        let prepared_map = Map::prepare_for_data_property(isolate, new_map, first, PropertyConstness::Const, value);
        // None to Smi generalization is trivial, map does not change.
        check_eq_5!(new_map.deref(), prepared_map.deref(), c"*new_map == *prepared_map");
        expectations.set_data_field_property_attributes(
            0,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        );
        check!(prepared_map.is_stable(), c"prepared_map->is_stable()");
        check!(expectations.check(prepared_map.deref()), c"expectations.Check(*prepared_map)");
        // Now create an object with |map|, migrate it to |prepared_map| and ensure
        // that the data property is uninitialized.
        let factory = isolate.factory();
        let obj = <DirectHandle<JSObject>>::from_handle(factory.new_js_object_from_map(
            map,
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::migrate_to_map(isolate, obj, prepared_map, 0);
        let index = FieldIndex::for_descriptor(prepared_map.deref(), first);
        check!(
            is_uninitialized_hole_object(obj.raw_fast_property_at(index).base),
            c"IsUninitializedHole(obj->RawFastPropertyAt(index))"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureAccessorToNonExistingDataField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 605)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 605), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 605), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest>::new_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

/// This test checks that the LookupIterator machinery involved in
/// JSObject::set_own_property_ignore_attributes() does not try to migrate object
/// to a map with a property with None representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        self.run_js(c"function getter() { return 1; };function setter() {};var o = {};Object.defineProperty(o, 'foo',                       { get: getter, set: setter,                         configurable: true, enumerable: true});".p());
        let foo_str = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"foo")));
        let obj_name = <DirectHandle<String>>::from_handle(factory.internalize_utf8_string(string_view::of(c"o")));
        let obj_value = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_handle_js_global_object(isolate.global_object()),
                DirectHandle::from_direct_handle(obj_name),
            )
            .to_handle_checked_2(),
        );
        check!(is_js_object(obj_value.deref_object()), c"IsJSObject(*obj_value)");
        let obj = cast::<JSObject, Object, _, DirectHandle<JSObject>>(obj_value);
        check_eq!(1, obj.map().number_of_own_descriptors(), c"1 == obj->map()->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        check!(
            is_accessor_pair(obj.map().instance_descriptors().get_strong_value(first)),
            c"IsAccessorPair( obj->map()->instance_descriptors()->GetStrongValue(first))"
        );
        let value = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::from_int(42).base),
            isolate,
        );
        JSObject::set_own_property_ignore_attributes(obj, DirectHandle::from_direct_handle(foo_str), value, NONE)
            .check();
        // Check that the property contains |value|.
        check_eq!(1, obj.map().number_of_own_descriptors(), c"1 == obj->map()->NumberOfOwnDescriptors()");
        let index = FieldIndex::for_descriptor(obj.map(), first);
        let the_value = obj.raw_fast_property_at(index).base;
        check!(is_smi_object(the_value), c"IsSmi(the_value)");
        check_eq!(42, Smi::to_int(the_value), c"42 == Smi::ToInt(the_value)");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_heavy_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureAccessorToNonExistingDataFieldHeavy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 671)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 671), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 671), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest>::new_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_heavy_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_VTABLE
        ));
        // This test checks that the LookupIterator machinery involved in
        // JSObject::set_own_property_ignore_attributes() does not try to migrate object
        // to a map with a property with None representation.
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

//
// A set of tests for field generalization case.

/// <Constness, Representation, FieldType> data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRFTData {
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub type_: DirectHandle<FieldType>,
}

pub unsafe fn create_dummy_optimized_code(isolate: Ptr<Isolate>) -> Handle_2<Code> {
    let mut buffer = rt::room!([u8; 1]);
    let mut desc = CodeDesc::new();
    desc.buffer = buffer.p().cast();
    desc.buffer_size = arraysize_2!(buffer);
    desc.instr_size = arraysize_2!(buffer);
    rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::TURBOFAN_JS));
    t.set_is_turbofanned()
        .set_empty_source_position_table()
        .set_deoptimization_data(DeoptimizationData::empty(isolate))
        .build()
}

pub unsafe fn check_code_object_for_deopt(
    from: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    code_field_type: DirectHandle<Code>,
    code_field_repr: DirectHandle<Code>,
    code_field_const: DirectHandle<Code>,
    expected_deopt: bool,
) {
    if !FieldType::equals(from.type_.deref_field_type(), expected.type_.deref_field_type()) {
        check_eq!(
            expected_deopt,
            code_field_type.marked_for_deoptimization(),
            c"expected_deopt == code_field_type->marked_for_deoptimization()"
        );
    } else {
        check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    }
    if !from.representation.equals(expected.representation) {
        check_eq!(
            expected_deopt,
            code_field_repr.marked_for_deoptimization(),
            c"expected_deopt == code_field_repr->marked_for_deoptimization()"
        );
    } else {
        check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    }
    if !code_field_const.is_null() {
        if from.constness != expected.constness {
            check_eq!(
                expected_deopt,
                code_field_const.marked_for_deoptimization(),
                c"expected_deopt == code_field_const->marked_for_deoptimization()"
            );
        } else {
            check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
        }
    }
}

/// This test ensures that field generalization at |property_index| is done
/// correctly independently of the fact that the |map| is detached from
/// transition tree or not.
///
///  {} - p0 - p1 - p2: |detach_point_map|
///                  |
///                  X - detached at |detach_property_at_index|
///                  |
///                  + - p3 - p4: |map|
///
/// Detaching does not happen if |detach_property_at_index| is -1.
pub unsafe fn test_generalize_field_i32(
    isolate: Ptr<Isolate>,
    detach_property_at_index: i32,
    property_index: i32,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    check!(
        detach_property_at_index >= -1 && detach_property_at_index < PROP_COUNT,
        c"detach_property_at_index >= -1 && detach_property_at_index < kPropCount"
    );
    let _cmp = property_index < PROP_COUNT;
    rt::check!(_cmp, v8_fatal, c"property_index < kPropCount");
    check_ne!(detach_property_at_index, property_index, c"detach_property_at_index != property_index");
    let is_detached_map = detach_property_at_index >= 0;
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    let mut detach_point_map = <DirectHandle<Map>>::new();
    for i in 0..PROP_COUNT {
        if i == property_index {
            map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
                map,
                NONE,
                from.constness,
                from.representation,
                from.type_,
            ));
        } else {
            map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
                map,
                NONE,
                PropertyConstness::Const,
                Representation::smi(),
                any_type,
            ));
            if i == detach_property_at_index {
                detach_point_map = map;
            }
        }
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    if is_detached_map {
        detach_point_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            detach_point_map,
            InternalIndex::new(detach_property_at_index as usize),
            PropertyKind::Data,
            NONE,
            Representation::double(),
            any_type,
        ));
        expectations.set_data_field(
            detach_property_at_index,
            PropertyConstness::Const,
            Representation::double(),
            any_type,
        );
        check!(map.is_deprecated(), c"map->is_deprecated()");
        check!(
            expectations
                .check_with_expected_nof(detach_point_map.deref(), detach_point_map.number_of_own_descriptors()),
            c"expectations.Check(*detach_point_map, detach_point_map->NumberOfOwnDescriptors())"
        );
    }
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(map.find_field_owner(InternalIndex::new(property_index as usize)), isolate);
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Create new maps by generalizing representation of propX field.
    let new_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
        isolate,
        map,
        InternalIndex::new(property_index as usize),
        PropertyKind::Data,
        NONE,
        to.representation,
        to.type_,
    ));
    expectations.set_data_field(property_index, expected.constness, expected.representation, expected.type_);
    check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
    check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
    let should_deopt: bool = if is_detached_map {
        check!(!map.is_stable(), c"!map->is_stable()");
        check!(map.is_deprecated(), c"map->is_deprecated()");
        check_ne_2!(map.deref(), new_map.deref(), c"*map != *new_map");
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency) && !field_owner.is_deprecated()
    } else if matches!(expected_alert, ChangeAlertMechanism::Deprecation) {
        check!(!map.is_stable(), c"!map->is_stable()");
        check!(map.is_deprecated(), c"map->is_deprecated()");
        check!(field_owner.is_deprecated(), c"field_owner->is_deprecated()");
        false
    } else {
        check!(!field_owner.is_deprecated(), c"!field_owner->is_deprecated()");
        // Map did not change, must be left stable.
        rt::check!(map.is_stable(), v8_fatal, c"map->is_stable()");
        check_eq_5!(map.deref(), new_map.deref(), c"*map == *new_map");
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency)
    };
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::from_handle(code_field_const),
        should_deopt,
    );
    // Check that all previous maps are not stable.
    let mut tmp = new_map.deref();
    loop {
        let back = TaggedObject::from_tagged_impl(tmp.get_back_pointer().base);
        if is_undefined_object(back) {
            break;
        }
        tmp = cast::<Map, Object, _, Tagged<Map>>(back);
        check!(!tmp.is_stable(), c"!tmp->is_stable()");
    }
    // Update all deprecated maps and check that they are now the same.
    let updated_map = Map::update(isolate, map);
    check_eq_5!(new_map.deref(), updated_map.deref(), c"*new_map == *updated_map");
    check_migration_target(isolate, map.deref(), updated_map.deref());
}

pub unsafe fn test_generalize_field(
    isolate: Ptr<Isolate>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
) {
    // Check the cases when the map being reconfigured is a part of the
    // transition tree.
    const { assert!(PROP_COUNT > 4) };
    let mut indices: [i32; 3] = [0, 2, PROP_COUNT - 1];
    let mut i: i32 = 0;
    while i < arraysize_2!(indices) {
        test_generalize_field_i32(
            isolate,
            -1,
            *indices.p().cast::<i32>().offset(i as isize),
            from,
            to,
            expected,
            expected_alert,
        );
        i += 1;
    }
    if !from.representation.is_none() {
        // Check the cases when the map being reconfigured is NOT a part of the
        // transition tree. "None -> anything" representation changes make sense
        // only for "attached" maps.
        let mut indices2: [i32; 2] = [0, PROP_COUNT - 1];
        let mut i: i32 = 0;
        while i < arraysize_2!(indices2) {
            test_generalize_field_i32(
                isolate,
                *indices2.p().cast::<i32>().offset(i as isize),
                2,
                from,
                to,
                expected,
                expected_alert,
            );
            i += 1;
        }
        // Check that reconfiguration to the very same field works correctly.
        let data = *from;
        test_generalize_field_i32(isolate, -1, 2, data.p(), data.p(), data.p(), ChangeAlertMechanism::NoAlert);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_smi_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeSmiFieldToDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 917)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 917), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 917), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest>::new_field_type_tracking_test_generalize_smi_field_to_double_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_smi_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeSmiFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 929)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 929), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 929), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest>::new_field_type_tracking_test_generalize_smi_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_double_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeDoubleFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 943)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 943), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 943), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest>::new_field_type_tracking_test_generalize_double_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_heap_object_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeHeapObjectFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 958)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 958), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 958), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest>::new_field_type_tracking_test_generalize_heap_object_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        current_type = expected_type;
        new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            ChangeAlertMechanism::NoAlert,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_heap_object_field_to_heap_object_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeHeapObjectFieldToHeapObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 973)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 973), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 973), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest>::new_field_type_tracking_test_generalize_heap_object_field_to_heap_object_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> Smi representation change is trivial.
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_smi_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeNoneFieldToSmi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1005)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1005), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1005), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToSmiTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest>::new_field_type_tracking_test_generalize_none_field_to_smi_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToSmiTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest),
    pub setup: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeNoneFieldToSmiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToSmiTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> Double representation change is NOT trivial.
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeNoneFieldToDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1019)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1019), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1019), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest>::new_field_type_tracking_test_generalize_none_field_to_double_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let none_type = FieldType::none_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        // None -> HeapObject representation change is trivial.
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_heap_object_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeNoneFieldToHeapObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1033)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1033), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1033), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest>::new_field_type_tracking_test_generalize_none_field_to_heap_object_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> HeapObject representation change is trivial.
        test_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeNoneFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1048)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1048), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1048), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest>::new_field_type_tracking_test_generalize_none_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

//
// A set of tests for field generalization case with Accessor properties.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let pair = <DirectHandle<AccessorPair>>::from_handle(create_accessor_pair(isolate, true, true));
        let accessor_prop = PROP_COUNT / 2;
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        for i in 0..PROP_COUNT {
            if i == accessor_prop {
                map = <DirectHandle<Map>>::from_handle(expectations.add_accessor_constant(map, NONE, pair));
            } else {
                map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
                    map,
                    NONE,
                    PropertyConstness::Mutable,
                    Representation::smi(),
                    any_type,
                ));
            }
        }
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check!(map.is_stable(), c"map->is_stable()");
        check!(expectations.check(map.deref()), c"expectations.Check(*map)");
        // Create new maps by generalizing representation of propX field.
        let maps = array::<DirectHandle<Map>, 7>::new_2();
        for i in 0..PROP_COUNT {
            if i == accessor_prop {
                // Skip accessor property reconfiguration.
                *maps.index_mut(i as usize).m() = *maps.index_mut((i - 1) as usize);
                continue;
            }
            let new_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
                isolate,
                map,
                InternalIndex::new(i as usize),
                PropertyKind::Data,
                NONE,
                Representation::double(),
                any_type,
            ));
            *maps.index_mut(i as usize).m() = new_map;
            expectations.set_data_field(i, PropertyConstness::Mutable, Representation::double(), any_type);
            check!(!map.is_stable(), c"!map->is_stable()");
            check!(map.is_deprecated(), c"map->is_deprecated()");
            check_ne_2!(map.deref(), new_map.deref(), c"*map != *new_map");
            check!(
                i == 0 || maps.index_mut((i - 1) as usize).is_deprecated(),
                c"i == 0 || maps[i - 1]->is_deprecated()"
            );
            check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
            check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
        }
        let active_map = *maps.index_mut((PROP_COUNT - 1) as usize);
        check!(!active_map.is_deprecated(), c"!active_map->is_deprecated()");
        // Update all deprecated maps and check that they are now the same.
        let mut updated_map = Map::update(isolate, map);
        check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
        check_migration_target(isolate, map.deref(), updated_map.deref());
        for i in 0..PROP_COUNT {
            updated_map = Map::update(isolate, *maps.index_mut(i as usize));
            check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
            check_migration_target(isolate, (*maps.index_mut(i as usize)).deref(), updated_map.deref());
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_field_with_accessor_properties_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"GeneralizeFieldWithAccessorProperties".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1066)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1066), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1066), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest>(TestFactoryImpl::<FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest>::new_field_type_tracking_test_generalize_field_with_accessor_properties_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_VTABLE));
        //
        // A set of tests for field generalization case with Accessor properties.
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

//
// A set of tests for attribute reconfiguration case.

/// This test ensures that field generalization is correctly propagated from one
/// branch of transition tree (|map2|) to another (|map|).
///
///             + - p2B - p3 - p4: |map2|
///             |
///  {} - p0 - p1 - p2A - p3 - p4: |map|
///
/// where "p2A" and "p2B" differ only in the attributes.
pub unsafe fn test_reconfigure_data_field_attribute_generalize_field(
    isolate: Ptr<Isolate>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
) {
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            from.constness,
            from.representation,
            from.type_,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let split_prop = PROP_COUNT / 2;
    rt::local!(expectations2 = Expectations::construct(isolate));
    let mut map2 = initial_map;
    for _ in 0..split_prop {
        map2 = expectations2.follow_data_transition(map2, NONE, from.constness, from.representation, from.type_);
    }
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        to.constness,
        to.representation,
        to.type_,
    ));
    for _ in split_prop + 1..PROP_COUNT {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            to.constness,
            to.representation,
            to.type_,
        ));
    }
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let code_src_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(map.find_field_owner(InternalIndex::new(split_prop as usize)), isolate);
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    let field_owner = Handle_2::with_object(map2.find_field_owner(InternalIndex::new(split_prop as usize)), isolate);
    DependentCode::install_dependency(
        isolate,
        code_src_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    check!(!code_src_field_const.marked_for_deoptimization(), c"!code_src_field_const->marked_for_deoptimization()");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be mosly left unchanged but marked unstable and if the
    // source property was constant it should also be transitioned to kMutable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(!code_src_field_const.marked_for_deoptimization(), c"!code_src_field_const->marked_for_deoptimization()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    for i in split_prop..PROP_COUNT {
        expectations.set_data_field(i, expected.constness, expected.representation, expected.type_);
    }
    if matches!(expected_alert, ChangeAlertMechanism::Deprecation) {
        // |map| should be deprecated and |new_map| should match new expectations.
        check!(map.is_deprecated(), c"map->is_deprecated()");
        check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
        check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
        check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
        check_ne_2!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
        check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::update(isolate, map);
        check_eq_5!(new_map.deref(), updated_map.deref(), c"*new_map == *updated_map");
        check_migration_target(isolate, map.deref(), updated_map.deref());
    } else {
        check!(
            matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency | ChangeAlertMechanism::NoAlert),
            c"expected_alert == kFieldOwnerDependency || expected_alert == kNoAlert"
        );
        // In case of in-place generalization |map| should be returned as a result
        // of the property reconfiguration, respective field types should be
        // generalized and respective code dependencies should be invalidated.
        // |map| should be NOT deprecated and it should match new expectations.
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_eq_5!(map.deref(), new_map.deref(), c"*map == *new_map");
        let expect_deopt = matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency);
        check_code_object_for_deopt(
            from,
            expected,
            DirectHandle::from_handle(code_field_type),
            DirectHandle::from_handle(code_field_repr),
            DirectHandle::from_handle(code_field_const),
            expect_deopt,
        );
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
        check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
        let updated_map = Map::update(isolate, map);
        check_eq_5!(new_map.deref(), updated_map.deref(), c"*new_map == *updated_map");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_double_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1266)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1266), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_double_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1297)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1297), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1297), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_double_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1330)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1330), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1330), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_double_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            ChangeAlertMechanism::NoAlert,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            ChangeAlertMechanism::NoAlert,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            ChangeAlertMechanism::NoAlert,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_obj_field_to_heap_obj_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1365)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1365), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1365), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_obj_field_to_heap_obj_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_object_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1448)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1448), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1448), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_object_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

/// Checks that given |map| is NOT deprecated, equals to given |new_map| and
/// matches expectations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckSameMap {
    pub _empty: u8,
}

impl CheckSameMap {
    #[inline]
    pub unsafe fn check(
        &self,
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: Ptr<Expectations>,
    ) {
        // |map| was not reconfigured, therefore it should stay stable.
        check!(map.is_stable(), c"map->is_stable()");
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_eq_5!(map.deref(), new_map.deref(), c"*map == *new_map");
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
        check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::update(isolate, map);
        check_eq_5!(new_map.deref(), updated_map.deref(), c"*new_map == *updated_map");
    }
}

/// Checks that given |map| is NOT deprecated and matches expectations.
/// |new_map| is unrelated to |map|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckUnrelated {
    pub _empty: u8,
}

impl CheckUnrelated {
    #[inline]
    pub unsafe fn check(
        &self,
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: Ptr<Expectations>,
    ) {
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_ne_2!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(expectations.check(map.deref()), c"expectations.Check(*map)");
        check!(new_map.is_stable(), c"new_map->is_stable()");
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
    }
}

/// Checks that given |map| is NOT deprecated, and |new_map| is a result of going
/// dictionary mode.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckNormalize {
    pub _empty: u8,
}

impl CheckNormalize {
    #[inline]
    pub unsafe fn check(
        &self,
        isolate: Ptr<Isolate>,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: Ptr<Expectations>,
    ) {
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check_ne_2!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(is_undefined(new_map.get_back_pointer()), c"IsUndefined(new_map->GetBackPointer())");
        check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
        check!(expectations.check_normalized(new_map.deref()), c"expectations.CheckNormalized(*new_map)");
    }
}

/// This test ensures that field generalization is correctly propagated from one
/// branch of transition tree (|map2|) to another (|map1|).
///
///             + - p2B - p3 - p4: |map2|
///             |
///  {} - p0 - p1: |map|
///             |
///             + - p2A - p3 - p4: |map1|
///                        |
///                        + - the property customized by the TestConfig provided
///
/// where "p2A" and "p2B" differ only in the attributes.
pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_normalize(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckNormalize>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    config.update_expectations(custom_prop_index, expectations1.p());
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_same_map(
    isolate: Ptr<Isolate>,
    config: Ptr<FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig>,
    checker: Ptr<CheckSameMap>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_same_map_2(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckSameMap>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_same_map_3(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckSameMap>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    config.update_expectations(custom_prop_index, expectations1.p());
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_same_map_4(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckSameMap>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    config.update_expectations(custom_prop_index, expectations1.p());
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_unrelated_2(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckUnrelated>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    checker.check(isolate, map1, new_map, expectations1.p());
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map_check_unrelated(
    isolate: Ptr<Isolate>,
    config: Ptr<
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig,
    >,
    checker: Ptr<CheckUnrelated>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = <DirectHandle<Map>>::from_handle(expectations1.add_data_field(
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = config.add_property_at_branch(1, expectations1.p(), map1);
    map1 =
        <DirectHandle<Map>>::from_handle(expectations1.add_data_field(map1, NONE, constness, representation, any_type));
    check!(!map1.is_deprecated(), c"!map1->is_deprecated()");
    check!(map1.is_stable(), c"map1->is_stable()");
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = config.add_property_at_branch(2, expectations2.p(), map2);
    map2 =
        <DirectHandle<Map>>::from_handle(expectations2.add_data_field(map2, NONE, constness, representation, any_type));
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = <DirectHandle<Map>>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    checker.check(isolate, map1, new_map, expectations1.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config =
            FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig::new(
                isolate,
            );
        // Two branches are "compatible" so the |map1| should NOT be deprecated.
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map_check_same_map(isolate, config.p(), checker.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_same_data_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1618)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1618), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1618), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_same_data_constant_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig {
    pub js_func: Handle_2<JSFunction>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { js_func: Handle_2::new() };
        let factory = isolate.factory();
        this.js_func =
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string()));
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        // Add the same data constant property at both transition tree branches.
        expectations.add_data_constant(map, NONE, DirectHandle::from_handle(self.js_func))
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map_check_same_map_4(isolate, config.p(), checker.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_data_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1649)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1649), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1649), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_data_field_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    pub js_func1: Handle_2<JSFunction>,
    pub js_func2: Handle_2<JSFunction>,
    pub function_type: DirectHandle<FieldType>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this =
            Self { js_func1: Handle_2::new(), js_func2: Handle_2::new(), function_type: DirectHandle::new() };
        let factory = isolate.factory();
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.empty_string());
        let sloppy_map = <DirectHandle<Map>>::from_handle(Map::copy_initial_map(
            isolate,
            DirectHandle::from_handle(isolate.function_map()),
        ));
        let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
            MaybeDirectHandle::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        this.function_type = FieldType::class_direct_handle(sloppy_map, isolate);
        check!(sloppy_map.is_stable(), c"sloppy_map->is_stable()");
        {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            this.js_func1 = t.set_map(sloppy_map).build();
        }
        {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            this.js_func2 = t.set_map(sloppy_map).build();
        }
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        let js_func = <DirectHandle<JSFunction>>::from_handle(*if branch_id == 1 {
            self.js_func1.p()
        } else {
            self.js_func2.p()
        });
        expectations.add_data_constant(map, NONE, js_func)
    }

    #[inline]
    pub unsafe fn update_expectations(&self, property_index: i32, expectations: Ptr<Expectations>) {
        expectations.set_data_field(
            property_index,
            PropertyConstness::Const,
            Representation::heap_object(),
            self.function_type,
        );
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest),
    pub set_up:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        test_reconfigure_property_custom_property_after_target_map_check_unrelated_2(isolate, config.p(), checker.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_acc_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1699)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1699), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1699), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_acc_constant_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig
{
    pub js_func: Handle_2<JSFunction>,
    pub pair: Handle_2<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { js_func: Handle_2::new(), pair: Handle_2::new() };
        let factory = isolate.factory();
        this.js_func =
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string()));
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            expectations.add_data_constant(map, NONE, DirectHandle::from_handle(self.js_func))
        } else {
            <DirectHandle<Map>>::from_handle(expectations.add_accessor_constant(
                map,
                NONE,
                DirectHandle::from_handle(self.pair),
            ))
        }
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest),
    pub set_up:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map_check_same_map_2(isolate, config.p(), checker.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_same_accessor_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1733)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1733), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1733), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_same_accessor_constant_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig {
    pub pair: Handle_2<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { pair: Handle_2::new() };
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        // Add the same accessor constant property at both transition tree
        // branches.
        DirectHandle::from_handle(expectations.add_accessor_constant(map, NONE, DirectHandle::from_handle(self.pair)))
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest),
    pub set_up:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        if IS_ACCESSOR_FIELD_SUPPORTED {
            let mut checker = rt::room!(CheckSameMap);
            test_reconfigure_property_custom_property_after_target_map_check_same_map_3(
                isolate,
                config.p(),
                checker.p(),
            );
        } else {
            // Currently we have a normalize case.
            let mut checker = rt::room!(CheckNormalize);
            test_reconfigure_property_custom_property_after_target_map_check_normalize(
                isolate,
                config.p(),
                checker.p(),
            );
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_acc_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1763)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1763), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1763), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_acc_field_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig {
    pub pair1: Handle_2<AccessorPair>,
    pub pair2: Handle_2<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { pair1: Handle_2::new(), pair2: Handle_2::new() };
        this.pair1 = create_accessor_pair(isolate, true, true);
        this.pair2 = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        let pair =
            <DirectHandle<AccessorPair>>::from_handle(*if branch_id == 1 { self.pair1.p() } else { self.pair2.p() });
        DirectHandle::from_handle(expectations.add_accessor_constant(map, NONE, pair))
    }

    #[inline]
    pub unsafe fn update_expectations(&self, property_index: i32, expectations: Ptr<Expectations>) {
        if IS_ACCESSOR_FIELD_SUPPORTED {
            expectations.set_accessor_field(property_index);
        } else {
            // Currently we have a normalize case and ACCESSOR property becomes
            // ACCESSOR_CONSTANT.
            expectations.set_accessor_constant(property_index, DirectHandle::from_handle(self.pair2));
        }
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest),
    pub set_up:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        test_reconfigure_property_custom_property_after_target_map_check_unrelated(isolate, config.p(), checker.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_data_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1807)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1807), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1807), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_data_field_after_target_map_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    pub isolate: Ptr<Isolate>,
    pub pair: Handle_2<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { isolate, pair: Handle_2::new() };
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        &self,
        branch_id: i32,
        expectations: Ptr<Expectations>,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            <DirectHandle<Map>>::from_handle(expectations.add_accessor_constant(
                map,
                NONE,
                DirectHandle::from_handle(self.pair),
            ))
        } else {
            let any_type = FieldType::any_with_isolate(self.isolate);
            <DirectHandle<Map>>::from_handle(expectations.add_data_field(
                map,
                NONE,
                PropertyConstness::Const,
                Representation::smi(),
                any_type,
            ))
        }
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestVtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest),
    pub set_up:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest),
    pub tear_down:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest),
    pub test_body:
        unsafe fn(*mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestVtable>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestVtable { destroy: |p0| unsafe { (*p0).destroy() }, delete: |p0| unsafe {
        (*p0).destroy();
        rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
    }, set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() }, tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() }, test_body: |p0| unsafe { (*p0).test_body() }, setup: |p0| unsafe {
        let p_ = Ptr::new(p0 as *mut Test).setup();
        p_.raw()
    } } },
));

//
// A set of tests for elements kind reconfiguration case.

/// This test ensures that in-place field generalization is correctly propagated
/// from one branch of transition tree (|map2|) to another (|map|).
///
///   + - p0 - p1 - p2A - p3 - p4: |map|
///   |
///  ek
///   |
///  {} - p0 - p1 - p2B - p3 - p4: |map2|
///
/// where "p2A" and "p2B" differ only in the representation/field type.
pub unsafe fn test_reconfigure_elements_kind_generalize_field_in_place(
    isolate: Ptr<Isolate>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
) {
    rt::local!(expectations = Expectations::construct_with_elements_kind(isolate, ElementsKind::PACKED_SMI_ELEMENTS));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = isolate.factory().new_contextful_map_for_current_context(
        instance_types::JS_ARRAY_TYPE,
        JSArray::HEADER_SIZE,
        ElementsKind::PACKED_SMI_ELEMENTS,
        0,
        AllocationType::Map,
    );
    initial_map.set_constructor(
        TaggedObject::from_tagged_impl(isolate.object_function().deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut map = initial_map;
    map = expectations.as_elements_kind(map, ElementsKind::PACKED_ELEMENTS);
    for _ in 0..PROP_COUNT {
        map = expectations.add_data_field(
            DirectHandle::from_handle(map),
            NONE,
            from.constness,
            from.representation,
            from.type_,
        );
    }
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check!(map.is_stable(), c"map->is_stable()");
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kDiffProp|
    // has different attributes), initialize expectations.
    let diff_prop = PROP_COUNT / 2;
    rt::local!(expectations2 = Expectations::construct_with_elements_kind(isolate, ElementsKind::PACKED_SMI_ELEMENTS));
    let mut map2 = <DirectHandle<Map>>::from_handle(initial_map);
    for i in 0..PROP_COUNT {
        if i == diff_prop {
            map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
                map2,
                NONE,
                to.constness,
                to.representation,
                to.type_,
            ));
        } else {
            map2 = <DirectHandle<Map>>::from_handle(expectations2.add_data_field(
                map2,
                NONE,
                from.constness,
                from.representation,
                from.type_,
            ));
        }
    }
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check!(map2.is_stable(), c"map2->is_stable()");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(map.find_field_owner(InternalIndex::new(diff_prop as usize)), isolate);
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Reconfigure elements kinds of |map2|, which should generalize
    // representations in |map|.
    let new_map: DirectHandle<Map> = {
        rt::local!(t = MapUpdater::construct(isolate, map2));
        t.reconfigure_elements_kind(ElementsKind::PACKED_ELEMENTS)
    };
    // |map2| should be left unchanged but marked unstable.
    check!(!map2.is_stable(), c"!map2->is_stable()");
    check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
    check_ne_2!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(expectations2.check(map2.deref()), c"expectations2.Check(*map2)");
    // In case of in-place generalization |map| should be returned as a result of
    // the elements kind reconfiguration, respective field types should be
    // generalized and respective code dependencies should be invalidated.
    // |map| should be NOT deprecated and it should match new expectations.
    expectations.set_data_field(diff_prop, expected.constness, expected.representation, expected.type_);
    check!(!map.is_deprecated(), c"!map->is_deprecated()");
    check_eq_5!(map.deref(), new_map.deref(), c"*map == *new_map");
    check_eq!(
        is_generalizable_to_property_constness(to.constness, from.constness),
        !code_field_const.marked_for_deoptimization(),
        c"IsGeneralizableTo(to.constness, from.constness) == !code_field_const->marked_for_deoptimization()"
    );
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::new(),
        false,
    );
    check!(!new_map.is_deprecated(), c"!new_map->is_deprecated()");
    check!(expectations.check(new_map.deref()), c"expectations.Check(*new_map)");
    let updated_map = Map::update(isolate, DirectHandle::from_handle(map));
    check_eq_5!(new_map.deref(), updated_map.deref(), c"*new_map == *updated_map");
    // Ensure Map::find_elements_kind_transitioned_map() is able to find the
    // transitioned map.
    let mut map_list: [DirectHandle<Map>; 1] = [updated_map];
    let transitioned_map =
        map2.find_elements_kind_transitioned_map(isolate, span::from_arr(map_list.p()), ConcurrencyMode::Synchronous);
    check_eq_5!(updated_map.deref(), transitioned_map, c"*updated_map == transitioned_map");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureElementsKind_GeneralizeSmiFieldToDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1957)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1957), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1957), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_double_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureElementsKind_GeneralizeSmiFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1984)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1984), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 1984), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_double_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureElementsKind_GeneralizeDoubleFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2013)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2013), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2013), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_double_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE: rt::Const<
    (rt::VTable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            }),
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            }),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_obj_field_to_heap_obj_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2044)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2044), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2044), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_obj_field_to_heap_obj_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::smi(),
                type_: any_type,
            }),
            Ptr::to(&mut CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            }),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_object_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2119)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2119), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_object_field_to_tagged_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE:
    rt::Const<(rt::VTable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

//
// A set of tests checking split map deprecation.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        for _ in 0..PROP_COUNT {
            map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
                map,
                NONE,
                PropertyConstness::Mutable,
                Representation::smi(),
                any_type,
            ));
        }
        check!(!map.is_deprecated(), c"!map->is_deprecated()");
        check!(map.is_stable(), c"map->is_stable()");
        // Generalize representation of property at index |kSplitProp|.
        let split_prop = PROP_COUNT / 2;
        let mut split_map = <DirectHandle<Map>>::new();
        let mut map2 = initial_map;
        for i in 0..split_prop + 1 {
            if i == split_prop {
                split_map = map2;
            }
            let name = TestWithIsolate::make_name(self, c"prop".p(), i);
            let target = MaybeDirectHandle::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
                isolate,
                map2,
                Tagged::from_tagged(name.deref()),
                PropertyKind::Data,
                NONE,
            ));
            check!(!target.is_null(), c"!target.is_null()");
            map2 = target.to_handle_checked();
        }
        map2 = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map2,
            InternalIndex::new(split_prop as usize),
            PropertyKind::Data,
            NONE,
            Representation::double(),
            any_type,
        ));
        expectations.set_data_field(split_prop, PropertyConstness::Mutable, Representation::double(), any_type);
        check!(
            expectations.check_with_expected_nof(split_map.deref(), split_prop),
            c"expectations.Check(*split_map, kSplitProp)"
        );
        check!(
            expectations.check_with_expected_nof(map2.deref(), split_prop + 1),
            c"expectations.Check(*map2, kSplitProp + 1)"
        );
        // At this point |map| should be deprecated and disconnected from the
        // transition tree.
        check!(map.is_deprecated(), c"map->is_deprecated()");
        check!(!split_map.is_deprecated(), c"!split_map->is_deprecated()");
        check!(map2.is_stable(), c"map2->is_stable()");
        check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
        // Fill in transition tree of |map2| so that it can't have more transitions.
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS {
            check!(
                TransitionsAccessor::can_have_more_transitions(isolate, map2),
                c"TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
            );
            let name = TestWithIsolate::make_name(self, c"foo".p(), i);
            Map::copy_with_field(
                isolate,
                map2,
                DirectHandle::from_direct_handle(name),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::smi(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
        }
        check!(
            !TransitionsAccessor::can_have_more_transitions(isolate, map2),
            c"!TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
        );
        // Try to update |map|, since there is no place for propX transition at |map2|
        // |map| should become normalized.
        let updated_map = Map::update(isolate, map);
        let checker = rt::room!(CheckNormalize);
        checker.check(isolate, map2, updated_map, expectations);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_property_split_map_transitions_overflow_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ReconfigurePropertySplitMapTransitionsOverflow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2155)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2155), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest>(TestFactoryImpl::<FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest>::new_field_type_tracking_test_reconfigure_property_split_map_transitions_overflow_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_VTABLE
        ));
        //
        // A set of tests checking split map deprecation.
        //
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

///
/// A set of tests involving special transitions (such as elements kind
/// transition, observed transition or prototype transition).
///
/// This test ensures that field generalization is correctly propagated from one
/// branch of transition tree (|map2|) to another (|map|).
///
///                            p4B: |map_b|
///                             ^
///                             |
///                             * - special transition
///                             |
///  {} - p0 - p1 - p2A - p3 - p4A: |map_a|
///
/// where "p4A" and "p4B" are exactly the same properties.
///
/// UpdateDirectionCheck::Fwd checks if updates to map_a propagate to map_b,
/// whereas UpdateDirectionCheck::Bwd checks if updates to map_b propagate back
/// to map_a.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateDirectionCheck {
    Fwd,
    Bwd,
}

pub unsafe fn test_generalize_field_with_special_transition_4(
    isolate: Ptr<Isolate>,
    config: Ptr<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::create(isolate, 0);
    for _ in 0..PROP_COUNT {
        map_a = expectations_a.add_data_field(
            DirectHandle::from_handle(map_a),
            NONE,
            from.constness,
            from.representation,
            from.type_,
        );
    }
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(map_a.is_stable(), c"map_a->is_stable()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    check!(map_a.owns_descriptors(), c"map_a->owns_descriptors()");
    let mut map_b = config.transition(DirectHandle::from_handle(map_a), expectations_b.p());
    // |map| should still match expectations.
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
    check!(map_b.is_stable(), c"map_b->is_stable()");
    check!(expectations_b.check(map_b.deref()), c"expectations_b.Check(*map_b)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(
        (if matches!(direction, UpdateDirectionCheck::Fwd) { map_b.p() } else { map_a.p() })
            .find_field_owner(InternalIndex::new(0)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; PROP_COUNT as usize]);
    rt::construct_array(updated_maps.cast::<DirectHandle<Map>>(), rt::len(updated_maps), |e_1| {
        *e_1.m() = <DirectHandle<Map>>::new()
    });
    for i in 0..PROP_COUNT {
        let mut new_map_a = <DirectHandle<Map>>::from_handle(map_a);
        let mut new_map_b = <DirectHandle<Map>>::from_handle(map_b);
        let map_to_change = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
            map_a.p()
        } else {
            map_b.p()
        });
        let changed_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            PropertyKind::Data,
            NONE,
            to.representation,
            to.type_,
        ));
        *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize).m() = changed_map;
        expectations_a.set_data_field(i, expected.constness, expected.representation, expected.type_);
        expectations_b.set_data_field(i, expected.constness, expected.representation, expected.type_);
        if matches!(direction, UpdateDirectionCheck::Fwd) {
            new_map_a = changed_map;
            check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
        } else {
            new_map_b = changed_map;
            check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if new_map_a.prototype().base.base.ne(new_map_b.prototype().base.base) {
            let mut tmp = *expectations_a;
            config.transition(new_map_a, tmp.p());
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
            // DCHECK_EQ(direction, UpdateDirectionCheck::Fwd);
        }
        match expected_alert {
            ChangeAlertMechanism::Deprecation => {
                check!(map_to_change.is_deprecated(), c"map_to_change->is_deprecated()");
                check_ne_2!(map_to_change.deref(), changed_map.deref(), c"*map_to_change != *changed_map");
                check!(
                    i == 0 || updated_maps.cast::<DirectHandle<Map>>().offset((i - 1) as isize).is_deprecated(),
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::update(isolate, map_to_change);
                check_eq_5!(changed_map.deref(), changed_map2.deref(), c"*changed_map == *changed_map2");
                new_map_a = Map::update(isolate, new_map_a);
                new_map_b = Map::update(isolate, new_map_b);
                check!(!new_map_a.is_deprecated(), c"!new_map_a->is_deprecated()");
                check!(!new_map_a.is_dictionary_map(), c"!new_map_a->is_dictionary_map()");
                check!(!new_map_b.is_deprecated(), c"!new_map_b->is_deprecated()");
                check!(!new_map_b.is_dictionary_map(), c"!new_map_b->is_dictionary_map()");
                // If Map::try_update() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = <DirectHandle<Map>>::new();
                check!(
                    Map::try_update(isolate, map_a).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_a.deref(), tmp_map.deref(), c"*new_map_a == *tmp_map");
                check!(
                    Map::try_update(isolate, map_b).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_b.deref(), tmp_map.deref(), c"*new_map_b == *tmp_map");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(!is_undefined(new_map_b.get_back_pointer()), c"!IsUndefined(new_map_b->GetBackPointer())");
            }
            ChangeAlertMechanism::FieldOwnerDependency => {
                check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
                check_eq_5!(map_a.deref(), new_map_a.deref(), c"*map_a == *new_map_a");
                check_ne_2!(map_a.deref(), new_map_b.deref(), c"*map_a != *new_map_b");
                check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
                check_eq_5!(map_b.deref(), new_map_b.deref(), c"*map_b == *new_map_b");
                check_ne_2!(map_b.deref(), new_map_a.deref(), c"*map_b != *new_map_a");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
            }
            ChangeAlertMechanism::NoAlert => {
                unreachable!();
            }
        }
    }
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::from_handle(code_field_const),
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency),
    );
    let active_map = updated_maps[(PROP_COUNT - 1) as usize];
    let old_map = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
        map_a.p()
    } else {
        map_b.p()
    });
    check!(!active_map.is_deprecated(), c"!active_map->is_deprecated()");
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::update(isolate, old_map);
    check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
    check_migration_target(isolate, map_a.deref(), updated_map.deref());
    for i in 0..PROP_COUNT {
        updated_map = Map::update(isolate, *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize));
        check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
        check_migration_target(
            isolate,
            (*updated_maps.cast::<DirectHandle<Map>>().offset(i as isize)).deref(),
            updated_map.deref(),
        );
    }
}

pub unsafe fn test_generalize_field_with_special_transition_2(
    isolate: Ptr<Isolate>,
    config: Ptr<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::create(isolate, 0);
    for _ in 0..PROP_COUNT {
        map_a = expectations_a.add_data_field(
            DirectHandle::from_handle(map_a),
            NONE,
            from.constness,
            from.representation,
            from.type_,
        );
    }
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(map_a.is_stable(), c"map_a->is_stable()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    check!(map_a.owns_descriptors(), c"map_a->owns_descriptors()");
    let mut map_b = config.transition(DirectHandle::from_handle(map_a), expectations_b.p());
    // |map| should still match expectations.
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
    check!(map_b.is_stable(), c"map_b->is_stable()");
    check!(expectations_b.check(map_b.deref()), c"expectations_b.Check(*map_b)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(
        (if matches!(direction, UpdateDirectionCheck::Fwd) { map_b.p() } else { map_a.p() })
            .find_field_owner(InternalIndex::new(0)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; PROP_COUNT as usize]);
    rt::construct_array(updated_maps.cast::<DirectHandle<Map>>(), rt::len(updated_maps), |e_1| {
        *e_1.m() = <DirectHandle<Map>>::new()
    });
    for i in 0..PROP_COUNT {
        let mut new_map_a = <DirectHandle<Map>>::from_handle(map_a);
        let mut new_map_b = <DirectHandle<Map>>::from_handle(map_b);
        let map_to_change = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
            map_a.p()
        } else {
            map_b.p()
        });
        let changed_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            PropertyKind::Data,
            NONE,
            to.representation,
            to.type_,
        ));
        *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize).m() = changed_map;
        expectations_a.set_data_field(i, expected.constness, expected.representation, expected.type_);
        expectations_b.set_data_field(i, expected.constness, expected.representation, expected.type_);
        if matches!(direction, UpdateDirectionCheck::Fwd) {
            new_map_a = changed_map;
            check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
        } else {
            new_map_b = changed_map;
            check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if new_map_a.prototype().base.base.ne(new_map_b.prototype().base.base) {
            let mut tmp = *expectations_a;
            config.transition(new_map_a, tmp.p());
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
            // DCHECK_EQ(direction, UpdateDirectionCheck::Fwd);
        }
        match expected_alert {
            ChangeAlertMechanism::Deprecation => {
                check!(map_to_change.is_deprecated(), c"map_to_change->is_deprecated()");
                check_ne_2!(map_to_change.deref(), changed_map.deref(), c"*map_to_change != *changed_map");
                check!(
                    i == 0 || updated_maps.cast::<DirectHandle<Map>>().offset((i - 1) as isize).is_deprecated(),
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::update(isolate, map_to_change);
                check_eq_5!(changed_map.deref(), changed_map2.deref(), c"*changed_map == *changed_map2");
                new_map_a = Map::update(isolate, new_map_a);
                new_map_b = Map::update(isolate, new_map_b);
                check!(!new_map_a.is_deprecated(), c"!new_map_a->is_deprecated()");
                check!(!new_map_a.is_dictionary_map(), c"!new_map_a->is_dictionary_map()");
                check!(!new_map_b.is_deprecated(), c"!new_map_b->is_deprecated()");
                check!(!new_map_b.is_dictionary_map(), c"!new_map_b->is_dictionary_map()");
                // If Map::try_update() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = <DirectHandle<Map>>::new();
                check!(
                    Map::try_update(isolate, map_a).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_a.deref(), tmp_map.deref(), c"*new_map_a == *tmp_map");
                check!(
                    Map::try_update(isolate, map_b).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_b.deref(), tmp_map.deref(), c"*new_map_b == *tmp_map");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(!is_undefined(new_map_b.get_back_pointer()), c"!IsUndefined(new_map_b->GetBackPointer())");
            }
            ChangeAlertMechanism::FieldOwnerDependency => {
                check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
                check_eq_5!(map_a.deref(), new_map_a.deref(), c"*map_a == *new_map_a");
                check_ne_2!(map_a.deref(), new_map_b.deref(), c"*map_a != *new_map_b");
                check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
                check_eq_5!(map_b.deref(), new_map_b.deref(), c"*map_b == *new_map_b");
                check_ne_2!(map_b.deref(), new_map_a.deref(), c"*map_b != *new_map_a");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
            }
            ChangeAlertMechanism::NoAlert => {
                unreachable!();
            }
        }
    }
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::from_handle(code_field_const),
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency),
    );
    let active_map = updated_maps[(PROP_COUNT - 1) as usize];
    let old_map = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
        map_a.p()
    } else {
        map_b.p()
    });
    check!(!active_map.is_deprecated(), c"!active_map->is_deprecated()");
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::update(isolate, old_map);
    check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
    check_migration_target(isolate, map_a.deref(), updated_map.deref());
    for i in 0..PROP_COUNT {
        updated_map = Map::update(isolate, *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize));
        check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
        check_migration_target(
            isolate,
            (*updated_maps.cast::<DirectHandle<Map>>().offset(i as isize)).deref(),
            updated_map.deref(),
        );
    }
}

pub unsafe fn test_generalize_field_with_special_transition_3(
    isolate: Ptr<Isolate>,
    config: Ptr<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::create(isolate, 0);
    for _ in 0..PROP_COUNT {
        map_a = expectations_a.add_data_field(
            DirectHandle::from_handle(map_a),
            NONE,
            from.constness,
            from.representation,
            from.type_,
        );
    }
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(map_a.is_stable(), c"map_a->is_stable()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    check!(map_a.owns_descriptors(), c"map_a->owns_descriptors()");
    let mut map_b = config.transition(DirectHandle::from_handle(map_a), expectations_b.p());
    // |map| should still match expectations.
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
    check!(map_b.is_stable(), c"map_b->is_stable()");
    check!(expectations_b.check(map_b.deref()), c"expectations_b.Check(*map_b)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(
        (if matches!(direction, UpdateDirectionCheck::Fwd) { map_b.p() } else { map_a.p() })
            .find_field_owner(InternalIndex::new(0)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; PROP_COUNT as usize]);
    rt::construct_array(updated_maps.cast::<DirectHandle<Map>>(), rt::len(updated_maps), |e_1| {
        *e_1.m() = <DirectHandle<Map>>::new()
    });
    for i in 0..PROP_COUNT {
        let mut new_map_a = <DirectHandle<Map>>::from_handle(map_a);
        let mut new_map_b = <DirectHandle<Map>>::from_handle(map_b);
        let map_to_change = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
            map_a.p()
        } else {
            map_b.p()
        });
        let changed_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            PropertyKind::Data,
            NONE,
            to.representation,
            to.type_,
        ));
        *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize).m() = changed_map;
        expectations_a.set_data_field(i, expected.constness, expected.representation, expected.type_);
        expectations_b.set_data_field(i, expected.constness, expected.representation, expected.type_);
        if matches!(direction, UpdateDirectionCheck::Fwd) {
            new_map_a = changed_map;
            check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
        } else {
            new_map_b = changed_map;
            check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if new_map_a.prototype().base.base.ne(new_map_b.prototype().base.base) {
            let mut tmp = *expectations_a;
            config.transition(new_map_a, tmp.p());
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
            // DCHECK_EQ(direction, UpdateDirectionCheck::Fwd);
        }
        match expected_alert {
            ChangeAlertMechanism::Deprecation => {
                check!(map_to_change.is_deprecated(), c"map_to_change->is_deprecated()");
                check_ne_2!(map_to_change.deref(), changed_map.deref(), c"*map_to_change != *changed_map");
                check!(
                    i == 0 || updated_maps.cast::<DirectHandle<Map>>().offset((i - 1) as isize).is_deprecated(),
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::update(isolate, map_to_change);
                check_eq_5!(changed_map.deref(), changed_map2.deref(), c"*changed_map == *changed_map2");
                new_map_a = Map::update(isolate, new_map_a);
                new_map_b = Map::update(isolate, new_map_b);
                check!(!new_map_a.is_deprecated(), c"!new_map_a->is_deprecated()");
                check!(!new_map_a.is_dictionary_map(), c"!new_map_a->is_dictionary_map()");
                check!(!new_map_b.is_deprecated(), c"!new_map_b->is_deprecated()");
                check!(!new_map_b.is_dictionary_map(), c"!new_map_b->is_dictionary_map()");
                // If Map::try_update() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = <DirectHandle<Map>>::new();
                check!(
                    Map::try_update(isolate, map_a).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_a.deref(), tmp_map.deref(), c"*new_map_a == *tmp_map");
                check!(
                    Map::try_update(isolate, map_b).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_b.deref(), tmp_map.deref(), c"*new_map_b == *tmp_map");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(!is_undefined(new_map_b.get_back_pointer()), c"!IsUndefined(new_map_b->GetBackPointer())");
            }
            ChangeAlertMechanism::FieldOwnerDependency => {
                check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
                check_eq_5!(map_a.deref(), new_map_a.deref(), c"*map_a == *new_map_a");
                check_ne_2!(map_a.deref(), new_map_b.deref(), c"*map_a != *new_map_b");
                check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
                check_eq_5!(map_b.deref(), new_map_b.deref(), c"*map_b == *new_map_b");
                check_ne_2!(map_b.deref(), new_map_a.deref(), c"*map_b != *new_map_a");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
            }
            ChangeAlertMechanism::NoAlert => {
                unreachable!();
            }
        }
    }
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::from_handle(code_field_const),
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency),
    );
    let active_map = updated_maps[(PROP_COUNT - 1) as usize];
    let old_map = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
        map_a.p()
    } else {
        map_b.p()
    });
    check!(!active_map.is_deprecated(), c"!active_map->is_deprecated()");
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::update(isolate, old_map);
    check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
    check_migration_target(isolate, map_a.deref(), updated_map.deref());
    for i in 0..PROP_COUNT {
        updated_map = Map::update(isolate, *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize));
        check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
        check_migration_target(
            isolate,
            (*updated_maps.cast::<DirectHandle<Map>>().offset(i as isize)).deref(),
            updated_map.deref(),
        );
    }
}

pub unsafe fn test_generalize_field_with_special_transition(
    isolate: Ptr<Isolate>,
    config: Ptr<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig>,
    from: Ptr<CRFTData>,
    to: Ptr<CRFTData>,
    expected: Ptr<CRFTData>,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::create(isolate, 0);
    for _ in 0..PROP_COUNT {
        map_a = expectations_a.add_data_field(
            DirectHandle::from_handle(map_a),
            NONE,
            from.constness,
            from.representation,
            from.type_,
        );
    }
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(map_a.is_stable(), c"map_a->is_stable()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    check!(map_a.owns_descriptors(), c"map_a->owns_descriptors()");
    let mut map_b = config.transition(DirectHandle::from_handle(map_a), expectations_b.p());
    // |map| should still match expectations.
    check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
    check!(expectations_a.check(map_a.deref()), c"expectations_a.Check(*map_a)");
    check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
    check!(map_b.is_stable(), c"map_b->is_stable()");
    check!(expectations_b.check(map_b.deref()), c"expectations_b.Check(*map_b)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle_2::with_object(
        (if matches!(direction, UpdateDirectionCheck::Fwd) { map_b.p() } else { map_a.p() })
            .find_field_owner(InternalIndex::new(0)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::from_handle(field_owner),
        Flags::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(!code_field_type.marked_for_deoptimization(), c"!code_field_type->marked_for_deoptimization()");
    check!(!code_field_repr.marked_for_deoptimization(), c"!code_field_repr->marked_for_deoptimization()");
    check!(!code_field_const.marked_for_deoptimization(), c"!code_field_const->marked_for_deoptimization()");
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; PROP_COUNT as usize]);
    rt::construct_array(updated_maps.cast::<DirectHandle<Map>>(), rt::len(updated_maps), |e_1| {
        *e_1.m() = <DirectHandle<Map>>::new()
    });
    for i in 0..PROP_COUNT {
        let mut new_map_a = <DirectHandle<Map>>::from_handle(map_a);
        let mut new_map_b = <DirectHandle<Map>>::from_handle(map_b);
        let map_to_change = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
            map_a.p()
        } else {
            map_b.p()
        });
        let changed_map = <DirectHandle<Map>>::from_handle(reconfigure_property(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            PropertyKind::Data,
            NONE,
            to.representation,
            to.type_,
        ));
        *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize).m() = changed_map;
        expectations_a.set_data_field(i, expected.constness, expected.representation, expected.type_);
        expectations_b.set_data_field(i, expected.constness, expected.representation, expected.type_);
        if matches!(direction, UpdateDirectionCheck::Fwd) {
            new_map_a = changed_map;
            check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
        } else {
            new_map_b = changed_map;
            check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if new_map_a.prototype().base.base.ne(new_map_b.prototype().base.base) {
            let mut tmp = *expectations_a;
            config.transition(new_map_a, tmp.p());
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
            // DCHECK_EQ(direction, UpdateDirectionCheck::Fwd);
        }
        match expected_alert {
            ChangeAlertMechanism::Deprecation => {
                check!(map_to_change.is_deprecated(), c"map_to_change->is_deprecated()");
                check_ne_2!(map_to_change.deref(), changed_map.deref(), c"*map_to_change != *changed_map");
                check!(
                    i == 0 || updated_maps.cast::<DirectHandle<Map>>().offset((i - 1) as isize).is_deprecated(),
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::update(isolate, map_to_change);
                check_eq_5!(changed_map.deref(), changed_map2.deref(), c"*changed_map == *changed_map2");
                new_map_a = Map::update(isolate, new_map_a);
                new_map_b = Map::update(isolate, new_map_b);
                check!(!new_map_a.is_deprecated(), c"!new_map_a->is_deprecated()");
                check!(!new_map_a.is_dictionary_map(), c"!new_map_a->is_dictionary_map()");
                check!(!new_map_b.is_deprecated(), c"!new_map_b->is_deprecated()");
                check!(!new_map_b.is_dictionary_map(), c"!new_map_b->is_dictionary_map()");
                // If Map::try_update() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = <DirectHandle<Map>>::new();
                check!(
                    Map::try_update(isolate, map_a).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_a.deref(), tmp_map.deref(), c"*new_map_a == *tmp_map");
                check!(
                    Map::try_update(isolate, map_b).to_handle_direct_handle(tmp_map.p()),
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                check_eq_5!(new_map_b.deref(), tmp_map.deref(), c"*new_map_b == *tmp_map");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(!is_undefined(new_map_b.get_back_pointer()), c"!IsUndefined(new_map_b->GetBackPointer())");
            }
            ChangeAlertMechanism::FieldOwnerDependency => {
                check!(!map_a.is_deprecated(), c"!map_a->is_deprecated()");
                check_eq_5!(map_a.deref(), new_map_a.deref(), c"*map_a == *new_map_a");
                check_ne_2!(map_a.deref(), new_map_b.deref(), c"*map_a != *new_map_b");
                check!(!map_b.is_deprecated(), c"!map_b->is_deprecated()");
                check_eq_5!(map_b.deref(), new_map_b.deref(), c"*map_b == *new_map_b");
                check_ne_2!(map_b.deref(), new_map_a.deref(), c"*map_b != *new_map_a");
                check!(expectations_b.check(new_map_b.deref()), c"expectations_b.Check(*new_map_b)");
                check!(expectations_a.check(new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
            }
            ChangeAlertMechanism::NoAlert => {
                unreachable!();
            }
        }
    }
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::from_handle(code_field_type),
        DirectHandle::from_handle(code_field_repr),
        DirectHandle::from_handle(code_field_const),
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency),
    );
    let active_map = updated_maps[(PROP_COUNT - 1) as usize];
    let old_map = <DirectHandle<Map>>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
        map_a.p()
    } else {
        map_b.p()
    });
    check!(!active_map.is_deprecated(), c"!active_map->is_deprecated()");
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::update(isolate, old_map);
    check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
    check_migration_target(isolate, map_a.deref(), updated_map.deref());
    for i in 0..PROP_COUNT {
        updated_map = Map::update(isolate, *updated_maps.cast::<DirectHandle<Map>>().offset(i as isize));
        check_eq_5!(active_map.deref(), updated_map.deref(), c"*active_map == *updated_map");
        check_migration_target(
            isolate,
            (*updated_maps.cast::<DirectHandle<Map>>().offset(i as isize)).deref(),
            updated_map.deref(),
        );
    }
}

rt::forward!(Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition_2<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>: test_generalize_field_with_special_transition(isolate: Self, config: Ptr<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>, from: Ptr<CRFTData>, to: Ptr<CRFTData>, expected: Ptr<CRFTData>, expected_alert: ChangeAlertMechanism, direction: UpdateDirectionCheck) = test_generalize_field_with_special_transition_4);
rt::forward!(Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition_2<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig>: test_generalize_field_with_special_transition(isolate: Self, config: Ptr<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig>, from: Ptr<CRFTData>, to: Ptr<CRFTData>, expected: Ptr<CRFTData>, expected_alert: ChangeAlertMechanism, direction: UpdateDirectionCheck) = test_generalize_field_with_special_transition_2);
rt::forward!(Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>: test_generalize_field_with_special_transition(isolate: Self, config: Ptr<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>, from: Ptr<CRFTData>, to: Ptr<CRFTData>, expected: Ptr<CRFTData>, expected_alert: ChangeAlertMechanism, direction: UpdateDirectionCheck) = test_generalize_field_with_special_transition_3);
rt::forward!(Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig>: test_generalize_field_with_special_transition(isolate: Self, config: Ptr<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig>, from: Ptr<CRFTData>, to: Ptr<CRFTData>, expected: Ptr<CRFTData>, expected_alert: ChangeAlertMechanism, direction: UpdateDirectionCheck) = test_generalize_field_with_special_transition);

pub trait TestGeneralizeFieldWithSpecialTransition_2<TestConfig>: Sized {
    unsafe fn test_generalize_field_with_special_transition(
        isolate: Ptr<Isolate>,
        config: Ptr<TestConfig>,
        from: Ptr<CRFTData>,
        to: Ptr<CRFTData>,
        expected: Ptr<CRFTData>,
        expected_alert: ChangeAlertMechanism,
        direction: UpdateDirectionCheck,
    );
}

pub unsafe fn test_multiple_elements_kind_transitions<TestConfig: Copy>(
    isolate: Ptr<Isolate>,
    config: Ptr<TestConfig>,
    direction: UpdateDirectionCheck,
) where
    Ptr<Isolate>: TestGeneralizeFieldWithSpecialTransition_2<TestConfig>,
{
    let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
    let any_type = FieldType::any_with_isolate(isolate);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition_2<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, direction);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition_2<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, direction);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition_2<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), ChangeAlertMechanism::Deprecation, direction);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let mut configs: [FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig; 3] = [
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                FROZEN,
                factory.frozen_symbol(),
                ElementsKind::HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                SEALED,
                factory.sealed_symbol(),
                ElementsKind::HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                NONE,
                factory.nonextensible_symbol(),
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        let mut t = rt::room!([UpdateDirectionCheck; 2]);
        *t.p().cast::<UpdateDirectionCheck>().m() = UpdateDirectionCheck::Fwd;
        *t.p().cast::<UpdateDirectionCheck>().add(1).m() = UpdateDirectionCheck::Bwd;
        let range = initializer_list::<UpdateDirectionCheck>::of(t.p().raw());
        for direction in rt::each(range.begin(), range.end()) {
            let mut i: usize = 0;
            while i < arraysize!(configs) {
                test_multiple_elements_kind_transitions(isolate, configs.p().cast::<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig>().add(i), *direction);
                i += 1;
            }
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_elements_kind_transition_from_map_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ElementsKindTransitionFromMapOwningDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2433)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2433), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest>(TestFactoryImpl::<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest>::new_field_type_tracking_test_elements_kind_transition_from_map_owning_descriptor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    pub isolate: Ptr<Isolate>,
    pub attributes: PropertyAttributes,
    pub symbol: Handle_2<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        attributes: PropertyAttributes,
        symbol: Handle_2<Symbol>,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn transition(&self, map: DirectHandle<Map>, expectations: Ptr<Expectations>) -> Handle_2<Map> {
        expectations.set_elements_kind(self.elements_kind);
        expectations.change_attributes_for_all_properties(self.attributes);
        Map::copy_for_prevent_extensions(
            self.isolate,
            map,
            self.attributes,
            DirectHandle::from_handle(self.symbol),
            c"CopyForPreventExtensions".p(),
            false,
        )
    }
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let mut configs: [FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig;
            3] = [
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                FROZEN,
                factory.frozen_symbol(),
                ElementsKind::HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                SEALED,
                factory.sealed_symbol(),
                ElementsKind::HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                NONE,
                factory.nonextensible_symbol(),
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        let mut t = rt::room!([UpdateDirectionCheck; 2]);
        *t.p().cast::<UpdateDirectionCheck>().m() = UpdateDirectionCheck::Fwd;
        *t.p().cast::<UpdateDirectionCheck>().add(1).m() = UpdateDirectionCheck::Bwd;
        let range = initializer_list::<UpdateDirectionCheck>::of(t.p().raw());
        for direction in rt::each(range.begin(), range.end()) {
            let mut i: usize = 0;
            while i < arraysize!(configs) {
                test_multiple_elements_kind_transitions(isolate, configs.p().cast::<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>().add(i), *direction);
                i += 1;
            }
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_elements_kind_transition_from_map_not_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"ElementsKindTransitionFromMapNotOwningDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2472)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2472), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2472), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest>(TestFactoryImpl::<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest>::new_field_type_tracking_test_elements_kind_transition_from_map_not_owning_descriptor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    pub isolate: Ptr<Isolate>,
    pub attributes: PropertyAttributes,
    pub symbol: Handle_2<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        attributes: PropertyAttributes,
        symbol: Handle_2<Symbol>,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn transition(&self, map: DirectHandle<Map>, expectations: Ptr<Expectations>) -> Handle_2<Map> {
        let any_type = FieldType::any_with_isolate(self.isolate);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        check!(map.owns_descriptors(), c"map->owns_descriptors()");
        Map::copy_with_field(
            self.isolate,
            map,
            DirectHandle::from_handle_string(TestWithIsolate::make_string_isolate(self.isolate, c"foo".p())),
            any_type,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            TransitionFlag::INSERT_TRANSITION,
        )
        .to_handle_checked();
        check!(!map.owns_descriptors(), c"!map->owns_descriptors()");
        expectations.set_elements_kind(self.elements_kind);
        expectations.change_attributes_for_all_properties(self.attributes);
        Map::copy_for_prevent_extensions(
            self.isolate,
            map,
            self.attributes,
            DirectHandle::from_handle(self.symbol),
            c"CopyForPreventExtensions".p(),
            false,
        )
    }
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub trait TestGeneralizeFieldWithSpecialTransition<TestConfig>: Sized {
    unsafe fn test_generalize_field_with_special_transition(
        isolate: Ptr<Isolate>,
        config: Ptr<TestConfig>,
        from: Ptr<CRFTData>,
        to: Ptr<CRFTData>,
        expected: Ptr<CRFTData>,
        expected_alert: ChangeAlertMechanism,
        direction: UpdateDirectionCheck,
    );
}

//
// A set of tests for the prototype transition case.
//
// This test ensures that field generalization is correctly propagated across an
// UpdatePrototype transition.
//
// In the case of prototype transitions the transition tree is actually
// reshaped as:
//
//  {} - p0B - p1B - p2B - p3B - p4B: |map_b|
//  ^
//  |
//  * - prototype transition
//  |
//  {} - p0A - p1A - p2A - p3A - p4A: |map_a|
//
//  And the updates go via the MapUpdater. Thus generalizations from map_a to
//  map_b happen during UpdatePrototype, (i.e., on the transition of the next
//  object).
//
// By design updates currently only happen in forward direction, i.e., changes
// to map_a are propagated to map_b, but not the inverse.

pub unsafe fn test_multiple_prototype_transitions<TestConfig: Copy>(isolate: Ptr<Isolate>, config: Ptr<TestConfig>)
where
    Ptr<Isolate>: TestGeneralizeFieldWithSpecialTransition<TestConfig>,
{
    let value_type = FieldType::class_direct_handle(DirectHandle::from_handle(Map::create(isolate, 0)), isolate);
    let any_type = FieldType::any_with_isolate(isolate);
    // Smi + HeapObject -> Tagged

    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    // HeapObject + HeapObject -> Tagged

    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    // Double + HeapObject -> Tagged

    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::heap_object(), type_: value_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type }), ChangeAlertMechanism::FieldOwnerDependency, UpdateDirectionCheck::Fwd);
    // Smi + Double -> Double

    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type }), ChangeAlertMechanism::Deprecation, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), ChangeAlertMechanism::Deprecation, UpdateDirectionCheck::Fwd);
    <Ptr<Isolate> as TestGeneralizeFieldWithSpecialTransition<TestConfig>>::test_generalize_field_with_special_transition(isolate, config, Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), Ptr::to(&mut CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type }), ChangeAlertMechanism::Deprecation, UpdateDirectionCheck::Fwd);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config =
            FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(isolate);
        test_multiple_prototype_transitions(isolate, config.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_prototype_transition_from_map_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrototypeTransitionFromMapOwningDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2668)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2668), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2668), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest>(TestFactoryImpl::<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest>::new_field_type_tracking_test_prototype_transition_from_map_owning_descriptor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    pub isolate: Ptr<Isolate>,
    pub prototype: Handle_2<JSObject>,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { isolate, prototype: Handle_2::new() };
        let factory = isolate.factory();
        this.prototype = factory.new_js_object_from_map(
            DirectHandle::from_handle(Map::create(isolate, 0)),
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn transition(&self, map: DirectHandle<Map>, expectations: Ptr<Expectations>) -> Handle_2<Map> {
        rt::local!(update = MapUpdater::construct(self.isolate, map));
        update.apply_prototype_transition(DirectHandle::from_handle_js_object(self.prototype))
    }
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut config =
            FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(isolate);
        test_multiple_prototype_transitions(isolate, config.p());
    }
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_prototype_transition_from_map_not_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrototypeTransitionFromMapNotOwningDescriptor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2689)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2689), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2689), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest>(TestFactoryImpl::<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest>::new_field_type_tracking_test_prototype_transition_from_map_not_owning_descriptor_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    pub isolate: Ptr<Isolate>,
    pub prototype: Handle_2<JSObject>,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { isolate, prototype: Handle_2::new() };
        let factory = isolate.factory();
        this.prototype = factory.new_js_object_from_map(
            DirectHandle::from_handle(Map::create(isolate, 0)),
            AllocationType::Young,
            MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn transition(&self, map: DirectHandle<Map>, expectations: Ptr<Expectations>) -> Handle_2<Map> {
        let any_type = FieldType::any_with_isolate(self.isolate);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        if map.owns_descriptors() {
            Map::copy_with_field(
                self.isolate,
                map,
                DirectHandle::from_handle_string(TestWithIsolate::make_string_isolate(self.isolate, c"foo".p())),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::smi(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
        }
        check!(!map.owns_descriptors(), c"!map->owns_descriptors()");
        rt::local!(update = MapUpdater::construct(self.isolate, map));
        update.apply_prototype_transition(DirectHandle::from_handle_js_object(self.prototype))
    }
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

//
// A set of tests for higher level transitioning mechanics.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataFieldOperator {
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub attributes: PropertyAttributes,
    pub heap_type: DirectHandle<FieldType>,
    pub value: DirectHandle<Object, Handle<Object>>,
}

impl TransitionToDataFieldOperator {
    #[inline]
    pub unsafe fn new(
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        value: DirectHandle<Object, Handle<Object>>,
        attributes: PropertyAttributes,
    ) -> Self {
        Self { constness, representation, attributes, heap_type, value }
    }

    #[inline]
    pub unsafe fn do_transition(&self, expectations: Ptr<Expectations>, map: DirectHandle<Map>) -> DirectHandle<Map> {
        expectations.transition_to_data_field(
            map,
            self.attributes,
            self.constness,
            self.representation,
            self.heap_type,
            self.value,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataConstantOperator {
    pub attributes: PropertyAttributes,
    pub value: Handle_2<JSFunction>,
}

impl TransitionToDataConstantOperator {
    #[inline]
    pub unsafe fn new(value: Handle_2<JSFunction>, attributes: PropertyAttributes) -> Self {
        Self { attributes, value }
    }

    #[inline]
    pub unsafe fn do_transition(&self, expectations: Ptr<Expectations>, map: DirectHandle<Map>) -> DirectHandle<Map> {
        expectations.transition_to_data_constant(map, self.attributes, DirectHandle::from_handle(self.value))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToAccessorConstantOperator {
    pub attributes: PropertyAttributes,
    pub pair: Handle_2<AccessorPair>,
}

impl TransitionToAccessorConstantOperator {
    #[inline]
    pub unsafe fn new(pair: Handle_2<AccessorPair>, attributes: PropertyAttributes) -> Self {
        Self { attributes, pair }
    }

    #[inline]
    pub unsafe fn do_transition(&self, expectations: Ptr<Expectations>, map: DirectHandle<Map>) -> DirectHandle<Map> {
        expectations.transition_to_accessor_constant(map, self.attributes, DirectHandle::from_handle(self.pair))
    }
}

/// Checks that field generalization happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldGeneralizationChecker {
    pub descriptor: i32,
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub attributes: PropertyAttributes,
    pub heap_type: DirectHandle<FieldType>,
}

impl FieldGeneralizationChecker {
    #[inline]
    pub unsafe fn new(
        descriptor: i32,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        attributes: PropertyAttributes,
    ) -> Self {
        Self { descriptor, constness, representation, attributes, heap_type }
    }

    #[inline]
    pub unsafe fn check(
        &self,
        isolate: Ptr<Isolate>,
        expectations: Ptr<Expectations>,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
        check!(map1.is_deprecated(), c"map1->is_deprecated()");
        check_ne_2!(map1.deref(), map2.deref(), c"*map1 != *map2");
        let updated_map = Map::update(isolate, map1);
        check_eq_5!(map2.deref(), updated_map.deref(), c"*map2 == *updated_map");
        check_migration_target(isolate, map1.deref(), updated_map.deref());
        expectations.set_data_field_property_attributes(
            self.descriptor,
            self.attributes,
            self.constness,
            self.representation,
            self.heap_type,
        );
        check!(expectations.check(map2.deref()), c"expectations->Check(*map2)");
    }
}

/// Checks that existing transition was taken as is.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameMapChecker {
    pub _empty: u8,
}

impl SameMapChecker {
    #[inline]
    pub unsafe fn check(
        &self,
        isolate: Ptr<Isolate>,
        expectations: Ptr<Expectations>,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        check!(!map2.is_deprecated(), c"!map2->is_deprecated()");
        check_eq_5!(map1.deref(), map2.deref(), c"*map1 == *map2");
        check!(expectations.check(map2.deref()), c"expectations->Check(*map2)");
    }
}

/// This test transitions to various property types under different
/// circumstances.
/// Plan:
/// 1) create a |map| with p0..p3 properties.
/// 2) create |map1| by adding "p4" to |map0|.
/// 3) create |map2| by transition to "p4" from |map0|.
///
///                       + - p4B: |map2|
///                       |
///  {} - p0 - p1 - pA - p3: |map|
///                       |
///                       + - p4A: |map1|
///
/// where "p4A" and "p4B" differ only in the attributes.
pub unsafe fn test_transition_to_transition_to_accessor_constant_operator(
    isolate: Ptr<Isolate>,
    transition_op1: Ptr<TransitionToAccessorConstantOperator>,
    transition_op2: Ptr<TransitionToAccessorConstantOperator>,
    checker: Ptr<SameMapChecker>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT - 1 {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        ));
    }
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = transition_op1.do_transition(expectations1.p(), map);
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    let mut expectations2 = *expectations;
    let map2 = transition_op2.do_transition(expectations2.p(), map);
    // Let the test customization do the check.
    checker.check(isolate, expectations2.p(), map1, map2);
}

pub unsafe fn test_transition_to_transition_to_data_constant_operator_transition_to_data_constant_operator(
    isolate: Ptr<Isolate>,
    transition_op1: Ptr<TransitionToDataConstantOperator>,
    transition_op2: Ptr<TransitionToDataConstantOperator>,
    checker: Ptr<SameMapChecker>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT - 1 {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        ));
    }
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = transition_op1.do_transition(expectations1.p(), map);
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    let mut expectations2 = *expectations;
    let map2 = transition_op2.do_transition(expectations2.p(), map);
    // Let the test customization do the check.
    checker.check(isolate, expectations2.p(), map1, map2);
}

pub unsafe fn test_transition_to_transition_to_data_constant_operator_transition_to_data_field_operator(
    isolate: Ptr<Isolate>,
    transition_op1: Ptr<TransitionToDataConstantOperator>,
    transition_op2: Ptr<TransitionToDataFieldOperator>,
    checker: Ptr<SameMapChecker>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT - 1 {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        ));
    }
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = transition_op1.do_transition(expectations1.p(), map);
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    let mut expectations2 = *expectations;
    let map2 = transition_op2.do_transition(expectations2.p(), map);
    // Let the test customization do the check.
    checker.check(isolate, expectations2.p(), map1, map2);
}

pub unsafe fn test_transition_to_transition_to_data_field_operator(
    isolate: Ptr<Isolate>,
    transition_op1: Ptr<TransitionToDataFieldOperator>,
    transition_op2: Ptr<TransitionToDataFieldOperator>,
    checker: Ptr<FieldGeneralizationChecker>,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT - 1 {
        map = <DirectHandle<Map>>::from_handle(expectations.add_data_field(
            map,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        ));
    }
    check!(expectations.check(map.deref()), c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = transition_op1.do_transition(expectations1.p(), map);
    check!(expectations1.check(map1.deref()), c"expectations1.Check(*map1)");
    let mut expectations2 = *expectations;
    let map2 = transition_op2.do_transition(expectations2.p(), map);
    // Let the test customization do the check.
    checker.check(isolate, expectations2.p(), map1, map2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestTransitionDataFieldToDataFieldTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let any_type = FieldType::any_with_isolate(isolate);
        let value1 = DirectHandle::<Object, Handle<Object>>::with_object_object(
            TaggedObject::from_tagged_impl(Smi::zero().base),
            isolate,
        );
        let mut transition_op1 = TransitionToDataFieldOperator::new(
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
            value1,
            NONE,
        );
        let value2 = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
            isolate.factory().new_heap_number_young(0.0),
        );
        let mut transition_op2 = TransitionToDataFieldOperator::new(
            PropertyConstness::Mutable,
            Representation::double(),
            any_type,
            value2,
            NONE,
        );
        let mut checker = FieldGeneralizationChecker::new(
            PROP_COUNT - 1,
            PropertyConstness::Mutable,
            Representation::double(),
            any_type,
            NONE,
        );
        test_transition_to_transition_to_data_field_operator(
            isolate,
            transition_op1.p(),
            transition_op2.p(),
            checker.p(),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_field_to_data_field_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionDataFieldToDataField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2920)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2920), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2920), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestTransitionDataFieldToDataFieldTest>(TestFactoryImpl::<FieldTypeTrackingTestTransitionDataFieldToDataFieldTest>::new_field_type_tracking_test_transition_data_field_to_data_field_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataFieldToDataFieldTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestTransitionDataFieldToDataFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestTransitionDataFieldToDataFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataFieldToDataFieldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let js_func =
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string()));
        let mut transition_op = TransitionToDataConstantOperator::new(js_func, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to_transition_to_data_constant_operator_transition_to_data_constant_operator(
            isolate,
            transition_op.p(),
            transition_op.p(),
            checker.p(),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_same_data_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionDataConstantToSameDataConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2939)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2939), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2939), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest>(TestFactoryImpl::<FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest>::new_field_type_tracking_test_transition_data_constant_to_same_data_constant_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let name = <DirectHandle<String>>::from_handle_internalized_string(factory.empty_string());
        let sloppy_map = <DirectHandle<Map>>::from_handle(Map::copy_initial_map(
            isolate,
            DirectHandle::from_handle(isolate.function_map()),
        ));
        let info = <DirectHandle<SharedFunctionInfo>>::from_handle(factory.new_shared_function_info_for_builtin(
            MaybeDirectHandle::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        check!(sloppy_map.is_stable(), c"sloppy_map->is_stable()");
        let js_func1: Handle_2<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            t.set_map(sloppy_map).build()
        };
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let js_func2: Handle_2<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    <DirectHandle<Context>>::from_handle_native_context(isolate.native_context())
                )
            );
            t.set_map(sloppy_map).build()
        };
        let mut transition_op2 = TransitionToDataConstantOperator::new(js_func2, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to_transition_to_data_constant_operator_transition_to_data_constant_operator(
            isolate,
            transition_op1.p(),
            transition_op2.p(),
            checker.p(),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_another_data_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionDataConstantToAnotherDataConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2951)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2951), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2951), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest>(TestFactoryImpl::<FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest>::new_field_type_tracking_test_transition_data_constant_to_another_data_constant_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestTransitionDataConstantToDataFieldTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let factory = isolate.factory();
        let any_type = FieldType::any_with_isolate(isolate);
        let js_func1 =
            factory.new_function_for_testing(DirectHandle::from_handle_internalized_string(factory.empty_string()));
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let value2 = DirectHandle::<Object, Handle<Object>>::from_handle_heap_number(
            isolate.factory().new_heap_number_young(0.0),
        );
        let mut transition_op2 = TransitionToDataFieldOperator::new(
            PropertyConstness::Mutable,
            Representation::tagged(),
            any_type,
            value2,
            NONE,
        );
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to_transition_to_data_constant_operator_transition_to_data_field_operator(
            isolate,
            transition_op1.p(),
            transition_op2.p(),
            checker.p(),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_data_field_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionDataConstantToDataField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2979)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2979), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2979), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestTransitionDataConstantToDataFieldTest>(TestFactoryImpl::<FieldTypeTrackingTestTransitionDataConstantToDataFieldTest>::new_field_type_tracking_test_transition_data_constant_to_data_field_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToDataFieldTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestTransitionDataConstantToDataFieldTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestTransitionDataConstantToDataFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToDataFieldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let pair = create_accessor_pair(isolate, true, true);
        let mut transition_op = TransitionToAccessorConstantOperator::new(pair, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to_transition_to_accessor_constant_operator(
            isolate,
            transition_op.p(),
            transition_op.p(),
            checker.p(),
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_accessor_constant_to_same_accessor_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionAccessorConstantToSameAccessorConstant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2998)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2998), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 2998), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest>(TestFactoryImpl::<FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest>::new_field_type_tracking_test_transition_accessor_constant_to_same_accessor_constant_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

// TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
// TEST(TransitionAccessorConstantToAnotherAccessorConstant)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestHoleyHeapNumberTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestHoleyHeapNumberTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestHoleyHeapNumberTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let mut mhn =
            isolate.factory().new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(HOLE_NAN_INT64);
        let _cmp = HOLE_NAN_INT64 == mhn.value_as_bits();
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        mhn = isolate.factory().new_heap_number_young(0.0);
        check_eq!(0, mhn.value_as_bits(), c"uint64_t{0} == mhn->value_as_bits()");
        mhn.set_value_as_bits(HOLE_NAN_INT64);
        let _cmp = HOLE_NAN_INT64 == mhn.value_as_bits();
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        // Ensure that new storage for uninitialized value or mutable heap number
        // with uninitialized sentinel (HOLE_NAN_INT64) is a mutable heap number
        // with uninitialized sentinel.
        let mut obj = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_3(Object::new_storage_for(
            isolate,
            Handle::from_handle(isolate.factory().uninitialized_value()),
            Representation::double(),
        ));
        check!(is_uninitialized_heap_number(obj.deref_object()), c"IsUninitializedHeapNumber(*obj)");
        obj = DirectHandle::<Object, Handle<Object>>::from_handle_smi_union_3(Object::new_storage_for(
            isolate,
            Handle::from_handle(mhn),
            Representation::double(),
        ));
        check!(is_heap_number(obj.deref_object()), c"IsHeapNumber(*obj)");
        let _cmp =
            HOLE_NAN_INT64 == cast::<HeapNumber, Object, _, Tagged<HeapNumber>>(obj.deref_object()).value_as_bits();
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == Cast<HeapNumber>(*obj)->value_as_bits()");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_holey_heap_number_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"HoleyHeapNumber".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3011)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3011), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3011), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestHoleyHeapNumberTest>(TestFactoryImpl::<FieldTypeTrackingTestHoleyHeapNumberTest>::new_field_type_tracking_test_holey_heap_number_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestHoleyHeapNumberTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_VTABLE));
        // TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
        // TEST(TransitionAccessorConstantToAnotherAccessorConstant)
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestHoleyHeapNumberTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest),
    pub setup: unsafe fn(*mut FieldTypeTrackingTestHoleyHeapNumberTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestHoleyHeapNumberTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestHoleyHeapNumberTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allow_natives_syntax = FlagScope::<bool>::construct(V8_FLAGS.p().allow_natives_syntax.p(), true));
        let store_func_source = c"function store(o, v) {  %SetNamedProperty(o, 'v', v);}".p();
        self.test_store_to_constant_field_plus_minus_zero(store_func_source, 1);
        self.test_store_to_constant_field_nan(store_func_source, 1);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_plus_minus_zero_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreToConstantField_PlusMinusZero".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3036)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3036), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3036), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest>(TestFactoryImpl::<FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest>::new_field_type_tracking_test_store_to_constant_field_plus_minus_zero_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    pub unsafe fn test_body(&self) {
        let store_func_source = c"function store(o, v) {  Object.defineProperty(o, 'v',                         {value: v,                          writable: true,                          configurable: true,                          enumerable: true});}".p();
        self.test_store_to_constant_field_plus_minus_zero(store_func_source, 1);
        self.test_store_to_constant_field_nan(store_func_source, 1);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_object_define_property_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreToConstantField_ObjectDefineProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3049)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3049), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3049), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest>(TestFactoryImpl::<FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest>::new_field_type_tracking_test_store_to_constant_field_object_define_property_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestStoreToConstantFieldReflectSetTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    pub unsafe fn test_body(&self) {
        let store_func_source = c"function store(o, v) {  Reflect.set(o, 'v', v);}".p();
        self.test_store_to_constant_field_plus_minus_zero(store_func_source, 1);
        self.test_store_to_constant_field_nan(store_func_source, 1);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_reflect_set_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreToConstantField_ReflectSet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3064)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3064), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3064), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestStoreToConstantFieldReflectSetTest>(TestFactoryImpl::<FieldTypeTrackingTestStoreToConstantFieldReflectSetTest>::new_field_type_tracking_test_store_to_constant_field_reflect_set_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldReflectSetTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldReflectSetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestStoreToConstantFieldReflectSetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldReflectSetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestStoreToConstantFieldStoreICTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    pub unsafe fn test_body(&self) {
        let store_func_source = c"function store(o, v) {  o.v = v;}".p();
        self.test_store_to_constant_field_plus_minus_zero(store_func_source, 1);
        self.test_store_to_constant_field_nan(store_func_source, 1);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_store_ic_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"StoreToConstantField_StoreIC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3075)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3075), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3075), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestStoreToConstantFieldStoreICTest>(TestFactoryImpl::<FieldTypeTrackingTestStoreToConstantFieldStoreICTest>::new_field_type_tracking_test_store_to_constant_field_store_ic_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldStoreICTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestStoreToConstantFieldStoreICTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestStoreToConstantFieldStoreICTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldStoreICTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestNormalizeToMigrationTargetTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        check!(
            is_normalized_map_cache(isolate.native_context().normalized_map_cache()),
            c"IsNormalizedMapCache(isolate->native_context()->normalized_map_cache())"
        );
        let base_map = <DirectHandle<Map>>::from_handle(Map::create(isolate, 4));
        let existing_normalized_map = <DirectHandle<Map>>::from_handle(Map::normalize(
            isolate,
            base_map,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_ExistingMap".p(),
        ));
        existing_normalized_map.set_is_migration_target(true);
        // Normalizing a second map should hit the normalized map cache, including it
        // being OK for the new map to be a migration target.
        check!(!base_map.is_migration_target(), c"!base_map->is_migration_target()");
        let new_normalized_map = <DirectHandle<Map>>::from_handle(Map::normalize(
            isolate,
            base_map,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_NewMap".p(),
        ));
        check_eq_5!(
            existing_normalized_map.deref(),
            new_normalized_map.deref(),
            c"*existing_normalized_map == *new_normalized_map"
        );
        check!(new_normalized_map.is_migration_target(), c"new_normalized_map->is_migration_target()");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_normalize_to_migration_target_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"NormalizeToMigrationTarget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3086)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3086), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3086), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestNormalizeToMigrationTargetTest>(TestFactoryImpl::<FieldTypeTrackingTestNormalizeToMigrationTargetTest>::new_field_type_tracking_test_normalize_to_migration_target_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestNormalizeToMigrationTargetTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestNormalizeToMigrationTargetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestNormalizeToMigrationTargetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestNormalizeToMigrationTargetTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest {
    pub unsafe fn test_body(&self) {
        const { assert!(RepresentationKind::NumRepresentations as i32 == 6) };
        for from in rt::values_in(TEST_BODY_REPS.p()) {
            let most_generic_rep = from.most_generic_in_place_change();
            check!(from.can_be_in_place_changed_to(most_generic_rep), c"from.CanBeInPlaceChangedTo(most_generic_rep)");
            let mut might_be_deprecated = false;
            for to in rt::values_in(TEST_BODY_REPS.p()) {
                // Skip representation narrowing cases.
                if !from.fits_into(to) {
                    continue;
                }
                if !from.can_be_in_place_changed_to(to) {
                    might_be_deprecated = true;
                }
            }
            check_eq!(
                from.might_cause_map_deprecation(),
                might_be_deprecated,
                c"from.MightCauseMapDeprecation() == might_be_deprecated"
            );
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_representation_predicates_are_in_sync_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"RepresentationPredicatesAreInSync".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3109)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3109), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestRepresentationPredicatesAreInSyncTest>(TestFactoryImpl::<FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest>::new_field_type_tracking_test_representation_predicates_are_in_sync_test())).0).release().cast())
    };
}

pub static TEST_BODY_REPS: rt::Global<[Representation; 6]> = rt::Global::new([
    Representation { kind: 0 },
    Representation { kind: 1 },
    Representation { kind: 2 },
    Representation { kind: 3 },
    Representation { kind: 4 },
    Representation { kind: 5 },
]);

impl FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestRepresentationPredicatesAreInSyncTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest),
    pub setup: unsafe fn(
        *mut FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestRepresentationPredicatesAreInSyncTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestRepresentationPredicatesAreInSyncTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    pub base: FieldTypeTrackingTest,
}

rt::derives!(FieldTypeTrackingTestCheckFitsRepresentationPredicateTest, base: FieldTypeTrackingTest);

impl FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    pub unsafe fn test_body(&self) {
        let factory = TestWithIsolate::i_isolate(self).factory();
        let smi_value = DirectHandle::<Smi, Handle<Smi>>::from_handle(factory.last_script_id());
        let double_value = <DirectHandle<HeapNumber>>::from_handle(factory.nan_value());
        let heapobject_value = <DirectHandle<OrderedHashMap>>::from_handle(factory.empty_ordered_hash_map());
        let rep_smi = Representation::smi();
        let rep_double = Representation::double();
        let rep_heapobject = Representation::heap_object();
        let rep_tagged = Representation::tagged();
        // Verify the behavior of Object::fits_representation() with and
        // without coercion. A Smi can be "coerced" into a Double
        // representation by converting it to a HeapNumber. If coercion is
        // disallowed, that query should fail.
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_smi, true)
                == Object::fits_representation(
                    TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
                    rep_smi,
                    false,
                );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == Object::FitsRepresentation(*smi_value, rep_smi, false)");
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_smi, true)
                == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == true");
        check_eq!(
            _cmp,
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_double, true),
            true,
            c"Object::FitsRepresentation(*smi_value, rep_double, true) == true"
        );
        check_eq!(
            _cmp,
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_double, false),
            false,
            c"Object::FitsRepresentation(*smi_value, rep_double, false) == false"
        );
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
            rep_heapobject,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
            rep_heapobject,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == Object::FitsRepresentation(*smi_value, rep_heapobject, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
            rep_heapobject,
            true,
        ) == false;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == false");
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_tagged, true)
                == Object::fits_representation(
                    TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
                    rep_tagged,
                    false,
                );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == Object::FitsRepresentation(*smi_value, rep_tagged, false)");
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_tagged, true)
                == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == true");
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(double_value.deref().base.base), rep_smi, true)
                == Object::fits_representation(
                    TaggedObject::from_tagged_impl(double_value.deref().base.base),
                    rep_smi,
                    false,
                );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == Object::FitsRepresentation(*double_value, rep_smi, false)");
        let _cmp =
            Object::fits_representation(TaggedObject::from_tagged_impl(double_value.deref().base.base), rep_smi, true)
                == false;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == false");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_double,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_double,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == Object::FitsRepresentation(*double_value, rep_double, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_double,
            true,
        ) == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == true");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_heapobject,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_heapobject,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == Object::FitsRepresentation(*double_value, rep_heapobject, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_heapobject,
            true,
        ) == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == true");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_tagged,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_tagged,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == Object::FitsRepresentation(*double_value, rep_tagged, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(double_value.deref().base.base),
            rep_tagged,
            true,
        ) == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == true");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_smi,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_smi,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == Object::FitsRepresentation(*heapobject_value, rep_smi, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_smi,
            true,
        ) == false;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == false");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_double,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_double,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == Object::FitsRepresentation(*heapobject_value, rep_double, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_double,
            true,
        ) == false;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == false");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_heapobject,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_heapobject,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == Object::FitsRepresentation(*heapobject_value, rep_heapobject, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_heapobject,
            true,
        ) == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == true");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_tagged,
            true,
        ) == Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_tagged,
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == Object::FitsRepresentation(*heapobject_value, rep_tagged, false)");
        let _cmp = Object::fits_representation(
            TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
            rep_tagged,
            true,
        ) == true;
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == true");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_check_fits_representation_predicate_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"FieldTypeTrackingTest".p(), rt::zeroed!(allocator<i8>))).0), c"CheckFitsRepresentationPredicate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3139)).0), get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3139), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".p(), 3139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrFieldTypeTrackingTestCheckFitsRepresentationPredicateTest>(TestFactoryImpl::<FieldTypeTrackingTestCheckFitsRepresentationPredicateTest>::new_field_type_tracking_test_check_fits_representation_predicate_test())).0).release().cast())
    };
}

impl FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        FieldTypeTrackingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { FieldTypeTrackingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestCheckFitsRepresentationPredicateTestVtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest),
    pub set_up: unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest),
    pub tear_down: unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest),
    pub test_body: unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest),
    pub setup:
        unsafe fn(*mut FieldTypeTrackingTestCheckFitsRepresentationPredicateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTestCheckFitsRepresentationPredicateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FieldTypeTrackingTestCheckFitsRepresentationPredicateTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
