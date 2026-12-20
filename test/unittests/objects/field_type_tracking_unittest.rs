// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/field-type-tracking-unittest.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::lib::array::ArrayMap;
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
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::logging::{
    check, check_eq, check_eq_3, check_eq_4, check_lt, check_ne, check_ne_3, cmp_eq_impl_6, cmp_eq_impl_bool,
    cmp_eq_impl_tagged_tagged, cmp_eq_impl_usize_2, cmp_lt_impl, cmp_ne_impl_usize, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, arraysize_2, bit_cast};
use crate::src::base::vector::vector_of_array_ref;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::{
    AllocationType, ConcurrencyMode, DONT_ADAPT, HOLE_NAN_INT64, HeapObjectReferenceType, NewJSObjectType, StoreOrigin,
};
use crate::src::copies::base::logging::{
    cmp_eq_impl_elements_kind, cmp_eq_impl_property_constness, cmp_eq_impl_property_kind,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, DirectHandleNullJSPrototype, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::{CodeBuilder, Factory, JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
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
use crate::src::objects::heap_object::{
    HeapObject, is_accessor_pair, is_heap_number, is_js_object, is_uninitialized_heap_number,
};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{Map, is_normalized_map_cache};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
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
use crate::src::objects::union::{
    Union, UnionHeapNumberBigInt, UnionHeapNumberHoleUninitializedHeapNumber, UnionPropertyCell,
};
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_field_type_tracking_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixinTestWithContext, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, make_name,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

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
//

pub unsafe fn create_accessor_pair(
    isolate: *mut Isolate,
    with_getter: bool,
    with_setter: bool,
) -> Handle<AccessorPair> {
    let factory = Isolate::factory(isolate);
    let pair = FactoryBase::<Factory>::new_accessor_pair(factory as *mut FactoryBase<Factory>);
    let empty_string = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
        factory as *mut FactoryBase<Factory>,
    ));
    if with_getter {
        let func = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(factory, empty_string));
        AccessorPair::set_getter(
            pair.arrow().arrow(),
            TaggedObject::from_tagged_impl(func.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    if with_setter {
        let func = DirectHandle::<JSFunction>::from_handle(Factory::new_function_for_testing(factory, empty_string));
        AccessorPair::set_setter(
            pair.arrow().arrow(),
            TaggedObject::from_tagged_impl(func.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

/// Check cached migration target map after Map::Update() and Map::try_update()
pub unsafe fn check_migration_target(isolate: *mut Isolate, old_map: Tagged<Map>, new_map: Tagged<Map>) {
    let target = TransitionsAccessor::get_migration_target(&mut TransitionsAccessor::new(isolate, old_map, false));
    if target.base.is_null() {
        return;
    }
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map, target);
    rt::check!(_cmp, v8_fatal, c"new_map == target");
    let _cmp = cmp_eq_impl_6::<Tagged<Map>, Tagged<Map>>(
        &MapUpdater::try_update_no_lock(isolate, old_map, ConcurrencyMode::Synchronous),
        &raw const target,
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
    pub isolate: *mut Isolate,
    pub elements_kind: ElementsKind,
    pub kinds: [PropertyKind; Expectations::MAX_PROPERTIES as usize],
    pub locations: [PropertyLocation; Expectations::MAX_PROPERTIES as usize],
    pub constnesses: [PropertyConstness; Expectations::MAX_PROPERTIES as usize],
    pub attributes: [PropertyAttributes; Expectations::MAX_PROPERTIES as usize],
    pub representations: [Representation; Expectations::MAX_PROPERTIES as usize],
    /// FieldType for kField, value for DATA_CONSTANT and getter for
    /// ACCESSOR_CONSTANT.
    pub values: [DirectHandle<Object>; Expectations::MAX_PROPERTIES as usize],
    /// Setter for ACCESSOR_CONSTANT.
    pub setter_values: [DirectHandle<Object>; Expectations::MAX_PROPERTIES as usize],
    pub number_of_properties: i32,
}

impl Expectations {
    pub const MAX_PROPERTIES: i32 = 10;

    #[inline]
    pub unsafe fn construct_with_elements_kind(this: *mut Self, isolate: *mut Isolate, elements_kind: ElementsKind) {
        (*this).isolate = isolate;
        (*this).elements_kind = elements_kind;
        rt::construct_array(
            &raw mut (*this).representations as *mut Representation,
            rt::len(&raw const (*this).representations),
            |e_1| *e_1 = Representation::new(),
        );
        rt::construct_array(
            &raw mut (*this).values as *mut DirectHandle<Object>,
            rt::len(&raw const (*this).values),
            |e_2| *e_2 = DirectHandle::<Object>::new(),
        );
        rt::construct_array(
            &raw mut (*this).setter_values as *mut DirectHandle<Object>,
            rt::len(&raw const (*this).setter_values),
            |e_3| *e_3 = DirectHandle::<Object>::new(),
        );
        (*this).number_of_properties = 0;
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        Self::construct_with_elements_kind(
            this,
            isolate,
            Map::elements_kind(JSFunction::initial_map(Isolate::object_function(isolate).arrow().arrow()).arrow()),
        );
    }

    #[inline]
    pub unsafe fn init(
        this: *mut Self,
        index: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        location: PropertyLocation,
        mut representation: Representation,
        mut value: DirectHandle<Object>,
    ) {
        check!(index < Self::MAX_PROPERTIES, c"index < MAX_PROPERTIES");
        *(&raw mut (*this).kinds as *mut PropertyKind).offset(index as isize) = kind;
        *(&raw mut (*this).locations as *mut PropertyLocation).offset(index as isize) = location;
        if matches!(kind, PropertyKind::Data)
            && matches!(location, PropertyLocation::Field)
            && is_transitionable_fast_elements_kind((*this).elements_kind)
        {
            // Maps with transitionable elements kinds must have the most general
            // field type.
            value = DirectHandle::<Object>::from_direct_handle_field_type(FieldType::any_with_isolate((*this).isolate));
            representation = Representation::tagged();
        }
        *(&raw mut (*this).constnesses as *mut PropertyConstness).offset(index as isize) = constness;
        *(&raw mut (*this).attributes as *mut PropertyAttributes).offset(index as isize) = attributes;
        *(&raw mut (*this).representations as *mut Representation).offset(index as isize) = representation;
        *(&raw mut (*this).values as *mut DirectHandle<Object>).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn print(this: *const Self) {
        rt::object!(os = StdoutStream::construct());
        print_str(
            basic_ostream::shl_i32(
                print_str(os as *mut basic_ostream, c"Expectations: #".as_ptr()),
                (*this).number_of_properties,
            ),
            c"\n".as_ptr(),
        );
        let mut i: i32 = 0;
        while i < (*this).number_of_properties {
            print_str(basic_ostream::shl_i32(print_str(os as *mut basic_ostream, c" ".as_ptr()), i), c": ".as_ptr());
            print_str(os as *mut basic_ostream, c"Descriptor @ ".as_ptr());
            if matches!(*(&raw const (*this).kinds as *const PropertyKind).offset(i as isize), PropertyKind::Data) {
                FieldType::print_to(
                    cast::<TaggedObject, Tagged<FieldType, TaggedObject>, FieldType, Object>(
                        (*(&raw const (*this).values as *const DirectHandle<Object>).offset(i as isize)).deref_object(),
                    ),
                    os as *mut basic_ostream,
                );
            } else {
                // Accessor
                print_str(
                    print_brief(
                        print_str(
                            print_brief(
                                print_str(os as *mut basic_ostream, c"(get: ".as_ptr()),
                                &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                                    (*(&raw const (*this).values as *const DirectHandle<Object>).offset(i as isize))
                                        .deref_object()
                                        .base,
                                ),
                            ),
                            c", set: ".as_ptr(),
                        ),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            (*(&raw const (*this).setter_values as *const DirectHandle<Object>).offset(i as isize))
                                .deref_object()
                                .base,
                        ),
                    ),
                    c") ".as_ptr(),
                );
            }
            print_str(os as *mut basic_ostream, c" (".as_ptr());
            if matches!(
                *(&raw const (*this).constnesses as *const PropertyConstness).offset(i as isize),
                PropertyConstness::Const
            ) {
                print_str(os as *mut basic_ostream, c"const ".as_ptr());
            }
            print_str(
                os as *mut basic_ostream,
                if matches!(*(&raw const (*this).kinds as *const PropertyKind).offset(i as isize), PropertyKind::Data) {
                    c"data ".as_ptr()
                } else {
                    c"accessor ".as_ptr()
                },
            );
            if matches!(
                *(&raw const (*this).locations as *const PropertyLocation).offset(i as isize),
                PropertyLocation::Field
            ) {
                print_str(
                    print_str(print_str(os as *mut basic_ostream, c"field".as_ptr()), c": ".as_ptr()),
                    (*(&raw const (*this).representations as *const Representation).offset(i as isize)).mnemonic(),
                );
            } else {
                print_str(os as *mut basic_ostream, c"descriptor".as_ptr());
            }
            print_str(
                print_property_attributes(
                    print_str(os as *mut basic_ostream, c", attrs: ".as_ptr()),
                    (&raw const (*this).attributes as *const PropertyAttributes).offset(i as isize),
                ),
                c")\n".as_ptr(),
            );
            i += 1;
        }
        print_str(os as *mut basic_ostream, c"\n".as_ptr());
    }

    #[inline]
    pub unsafe fn set_elements_kind(this: *mut Self, elements_kind: ElementsKind) {
        (*this).elements_kind = elements_kind;
    }

    #[inline]
    pub unsafe fn set_data_field_property_attributes(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        Self::init(
            this,
            index,
            PropertyKind::Data,
            attrs,
            constness,
            PropertyLocation::Field,
            representation,
            DirectHandle::<Object>::from_direct_handle_field_type(field_type),
        );
    }

    #[inline]
    pub unsafe fn set_data_field(
        this: *mut Self,
        index: i32,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        Self::set_data_field_property_attributes(
            this,
            index,
            *(&raw mut (*this).attributes as *mut PropertyAttributes).offset(index as isize),
            constness,
            representation,
            field_type,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_field_with_attrs(this: *mut Self, index: i32, attrs: PropertyAttributes) {
        Self::init(
            this,
            index,
            PropertyKind::Accessor,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Descriptor,
            Representation::tagged(),
            DirectHandle::<Object>::from_direct_handle_field_type(FieldType::any_with_isolate((*this).isolate)),
        );
    }

    #[inline]
    pub unsafe fn set_accessor_field(this: *mut Self, index: i32) {
        Self::set_accessor_field_with_attrs(
            this,
            index,
            *(&raw mut (*this).attributes as *mut PropertyAttributes).offset(index as isize),
        );
    }

    #[inline]
    pub unsafe fn set_data_constant(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) {
        let field_type = DirectHandle::<FieldType>::with_object_field_type(
            FieldType::class(HeapObject::map(value.arrow().arrow().arrow() as *const HeapObject)),
            (*this).isolate,
        );
        Self::init(
            this,
            index,
            PropertyKind::Data,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Field,
            Representation::heap_object(),
            DirectHandle::<Object>::from_direct_handle_field_type(field_type),
        );
    }

    #[inline]
    pub unsafe fn set_accessor_constant_property_attributes_object(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
    ) {
        Self::init(
            this,
            index,
            PropertyKind::Accessor,
            attrs,
            PropertyConstness::Const,
            PropertyLocation::Descriptor,
            Representation::tagged(),
            getter,
        );
        *(&raw mut (*this).setter_values as *mut DirectHandle<Object>).offset(index as isize) = setter;
    }

    #[inline]
    pub unsafe fn set_accessor_constant_property_attributes(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) {
        let getter = DirectHandle::<Object>::with_object_object(
            AccessorPair::getter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let setter = DirectHandle::<Object>::with_object_object(
            AccessorPair::setter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        Self::set_accessor_constant_property_attributes_object(this, index, attrs, getter, setter);
    }

    #[inline]
    pub unsafe fn set_accessor_constant_object(
        this: *mut Self,
        index: i32,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
    ) {
        Self::set_accessor_constant_property_attributes_object(
            this,
            index,
            *(&raw mut (*this).attributes as *mut PropertyAttributes).offset(index as isize),
            getter,
            setter,
        );
    }

    #[inline]
    pub unsafe fn set_accessor_constant(this: *mut Self, index: i32, pair: DirectHandle<AccessorPair>) {
        let getter = DirectHandle::<Object>::with_object_object(
            AccessorPair::getter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let setter = DirectHandle::<Object>::with_object_object(
            AccessorPair::setter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        Self::set_accessor_constant_object(this, index, getter, setter);
    }

    #[inline]
    pub unsafe fn check_descriptor_array(
        this: *const Self,
        descriptors: Tagged<DescriptorArray>,
        descriptor: InternalIndex,
    ) -> bool {
        let details = DescriptorArray::get_details(descriptors.arrow(), descriptor);
        if details.kind() != *(&raw const (*this).kinds as *const PropertyKind).offset(descriptor.as_int() as isize) {
            return false;
        }
        if details.location()
            != *(&raw const (*this).locations as *const PropertyLocation).offset(descriptor.as_int() as isize)
        {
            return false;
        }
        if details.constness()
            != *(&raw const (*this).constnesses as *const PropertyConstness).offset(descriptor.as_int() as isize)
        {
            return false;
        }
        let expected_attributes =
            *(&raw const (*this).attributes as *const PropertyAttributes).offset(descriptor.as_int() as isize);
        if details.attributes() != expected_attributes {
            return false;
        }
        let expected_representation =
            *(&raw const (*this).representations as *const Representation).offset(descriptor.as_int() as isize);
        if !details.representation().equals(expected_representation) {
            return false;
        }
        let expected_value = (*(&raw const (*this).values as *const DirectHandle<Object>)
            .offset(descriptor.as_int() as isize))
        .deref_object();
        if matches!(details.location(), PropertyLocation::Field) {
            if matches!(details.kind(), PropertyKind::Data) {
                let type_ = DescriptorArray::get_field_type(descriptors.arrow(), descriptor);
                cast::<TaggedObject, Tagged<FieldType, TaggedObject>, FieldType, Object>(expected_value)
                    .base
                    .base
                    .eq(type_.base.base)
            } else {
                // Accessor
                unreachable!()
            }
        } else {
            let _cmp = cmp_eq_impl_property_kind(PropertyKind::Accessor, details.kind());
            rt::check!(_cmp, v8_fatal, c"PropertyKind::kAccessor == details.kind()");
            let value = DescriptorArray::get_strong_value(descriptors.arrow(), descriptor);
            if value.base.eq(expected_value.base) {
                return true;
            }
            if !is_accessor_pair(value) {
                return false;
            }
            let pair = cast::<TaggedObject, Tagged<AccessorPair>, AccessorPair, Object>(value);
            AccessorPair::equals(
                pair.arrow(),
                expected_value,
                (*(&raw const (*this).setter_values as *const DirectHandle<Object>)
                    .offset(descriptor.as_int() as isize))
                .deref_object(),
            )
        }
    }

    #[inline]
    pub unsafe fn check_with_expected_nof(this: *const Self, map: Tagged<Map>, expected_nof: i32) -> bool {
        let _cmp = cmp_eq_impl_elements_kind((*this).elements_kind, Map::elements_kind(map.arrow()));
        rt::check!(_cmp, v8_fatal, c"elements_kind_ == map->elements_kind()");
        check!((*this).number_of_properties <= Self::MAX_PROPERTIES, c"number_of_properties_ <= MAX_PROPERTIES");
        check_eq!(
            expected_nof,
            Map::number_of_own_descriptors(map.arrow()),
            c"expected_nof == map->NumberOfOwnDescriptors()"
        );
        check!(!Map::is_dictionary_map(map.arrow()), c"!map->is_dictionary_map()");
        let descriptors = Map::instance_descriptors(map.arrow());
        check!(expected_nof <= (*this).number_of_properties, c"expected_nof <= number_of_properties_");
        let mut range = InternalIndexRange::new(expected_nof as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            if !Self::check_descriptor_array(this, descriptors, i) {
                Self::print(this);
                return false;
            }
            InternalIndex::inc(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn check(this: *const Self, map: Tagged<Map>) -> bool {
        Self::check_with_expected_nof(this, map, (*this).number_of_properties)
    }

    #[inline]
    pub unsafe fn check_normalized(this: *const Self, map: Tagged<Map>) -> bool {
        check!(Map::is_dictionary_map(map.arrow()), c"map->is_dictionary_map()");
        let _cmp = cmp_eq_impl_elements_kind((*this).elements_kind, Map::elements_kind(map.arrow()));
        rt::check!(_cmp, v8_fatal, c"elements_kind_ == map->elements_kind()");
        // TODO(leszeks): Iterate over the key/value pairs of the map and compare
        // them against the expected fields.
        true
    }

    //
    // Helper methods for initializing expectations and adding properties to
    // given |map|.
    //

    #[inline]
    pub unsafe fn as_elements_kind(this: *mut Self, mut map: Handle<Map>, elements_kind: ElementsKind) -> Handle<Map> {
        (*this).elements_kind = elements_kind;
        map = Map::as_elements_kind((*this).isolate, DirectHandle::<Map>::from_handle(map), elements_kind);
        let _cmp = cmp_eq_impl_elements_kind((*this).elements_kind, Map::elements_kind(map.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"elements_kind_ == map->elements_kind()");
        map
    }

    #[inline]
    pub unsafe fn change_attributes_for_all_properties(this: *mut Self, attributes: PropertyAttributes) {
        let mut i: i32 = 0;
        while i < (*this).number_of_properties {
            *(&raw mut (*this).attributes as *mut PropertyAttributes).offset(i as isize) = attributes;
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn add_data_field(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) -> Handle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_data_field_property_attributes(
            this,
            property_index,
            attributes,
            constness,
            representation,
            field_type,
        );
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        Map::copy_with_field(
            (*this).isolate,
            map,
            DirectHandle::<Name>::from_direct_handle(name),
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
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_data_constant(this, property_index, attributes, value);
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        DirectHandle::from_handle(
            Map::copy_with_constant(
                (*this).isolate,
                map,
                DirectHandle::<Name>::from_direct_handle(name),
                DirectHandle::<Object>::from_direct_handle_js_function(value),
                attributes,
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked(),
        )
    }

    #[inline]
    pub unsafe fn transition_to_data_field(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_data_field_property_attributes(
            this,
            property_index,
            attributes,
            constness,
            representation,
            heap_type,
        );
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        Map::transition_to_data_property(
            (*this).isolate,
            map,
            DirectHandle::<Name>::from_direct_handle(name),
            value,
            attributes,
            constness,
            StoreOrigin::Named,
        )
    }

    #[inline]
    pub unsafe fn transition_to_data_constant(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_data_constant(this, property_index, attributes, value);
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        Map::transition_to_data_property(
            (*this).isolate,
            map,
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_js_function(value),
            attributes,
            PropertyConstness::Const,
            StoreOrigin::Named,
        )
    }

    #[inline]
    pub unsafe fn follow_data_transition(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
    ) -> DirectHandle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_data_field_property_attributes(
            this,
            property_index,
            attributes,
            constness,
            representation,
            heap_type,
        );
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        let target = MaybeDirectHandle::<Map>::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
            (*this).isolate,
            map,
            <Tagged<Name>>::from_tagged::<String>(name.deref()),
            PropertyKind::Data,
            attributes,
        ));
        check!(!target.is_null(), c"!target.is_null()");
        target.to_handle_checked()
    }

    #[inline]
    pub unsafe fn add_accessor_constant(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> Handle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_accessor_constant_property_attributes(this, property_index, attributes, pair);
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        let mut d = Descriptor::accessor_constant(
            DirectHandle::<Name>::from_direct_handle(name),
            DirectHandle::<Object>::from_direct_handle_accessor_pair(pair),
            attributes,
        );
        Map::copy_insert_descriptor((*this).isolate, map, &raw mut d, TransitionFlag::INSERT_TRANSITION)
    }

    #[inline]
    pub unsafe fn transition_to_accessor_constant(
        this: *mut Self,
        mut map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> DirectHandle<Map> {
        check_eq!(
            (*this).number_of_properties,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"number_of_properties_ == map->NumberOfOwnDescriptors()"
        );
        let property_index = (*this).number_of_properties;
        (*this).number_of_properties = property_index.wrapping_add(1);
        Self::set_accessor_constant_property_attributes(this, property_index, attributes, pair);
        let name = make_name((*this).isolate, c"prop".as_ptr(), property_index);
        let getter = DirectHandle::<Object>::with_object_object(
            AccessorPair::getter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let setter = DirectHandle::<Object>::with_object_object(
            AccessorPair::setter(pair.arrow().arrow().arrow()),
            (*this).isolate,
        );
        let descriptor = DescriptorArray::search_with_cache(
            Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(),
            (*this).isolate,
            <Tagged<Name>>::from_tagged::<String>(name.deref()),
            map.deref(),
        );
        map = Map::transition_to_accessor_property(
            (*this).isolate,
            map,
            DirectHandle::<Name>::from_direct_handle(name),
            descriptor,
            getter,
            setter,
            attributes,
        );
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check!(!Map::is_dictionary_map(map.arrow().arrow().arrow()), c"!map->is_dictionary_map()");
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest {
    pub base: WithInternalIsolateMixinTestWithContext,
}

impl FieldTypeTrackingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::construct(this as *mut WithInternalIsolateMixinTestWithContext);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinTestWithContext::destroy(this as *mut WithInternalIsolateMixinTestWithContext);
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        args: Handle<JSObject>,
        args_3: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut arguments: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_js_object(args), DirectHandle::<Object>::from_handle(args_3)];
        MaybeDirectHandle::from_maybe_handle(Execution::call(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), DirectHandle::<Object>::from_direct_handle_js_function(function), DirectHandle::<Object>::from_handle_undefined(FactoryBase::<Factory>::undefined_value(Isolate::factory(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>)) as *mut FactoryBase<Factory>)), vector_of_array_ref::<DirectHandle<Object>, 2>(&raw mut arguments).to_object_direct_handle_vector()))
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field(
        this: *mut Self,
        store_func_source: *const i8,
        value1: Handle<Object>,
        value2: Handle<Object>,
        expected_rep: Representation,
        expected_constness: PropertyConstness,
        store_repetitions: i32,
    ) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            store_func_source,
        );
        let store_func = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::get_global_isolate(isolate, c"store".as_ptr());
        let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 4));
        // Store value1 to obj1 and check that it got property with expected
        // representation and constness.
        let obj1 = Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        for _ in 0..store_repetitions {
            Self::call(this, store_func, obj1, value1).check();
        }
        let map = DirectHandle::<Map>::with_object(HeapObject::map(obj1.arrow().arrow() as *const HeapObject), isolate);
        check!(!Map::is_dictionary_map(map.arrow().arrow().arrow()), c"!map->is_dictionary_map()");
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check_eq!(
            1,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"1 == map->NumberOfOwnDescriptors()"
        );
        let first = InternalIndex::new(0);
        check!(
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .representation()
                .equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = cmp_eq_impl_property_constness(
            PropertyConstness::Const,
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .constness(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj2 and check that it got same map and property details
        // did not change.
        let obj2 = Factory::new_js_object_from_map(
            Isolate::factory(isolate),
            initial_map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        Self::call(this, store_func, obj2, value2).check();
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map.deref(),
            HeapObject::map(obj2.arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"*map == obj2->map()");
        check!(!Map::is_dictionary_map(map.arrow().arrow().arrow()), c"!map->is_dictionary_map()");
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check_eq!(
            1,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"1 == map->NumberOfOwnDescriptors()"
        );
        check!(
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .representation()
                .equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = cmp_eq_impl_property_constness(
            PropertyConstness::Const,
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .constness(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj1 and check that property became mutable.
        Self::call(this, store_func, obj1, value2).check();
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(
            map.deref(),
            HeapObject::map(obj1.arrow().arrow() as *const HeapObject),
        );
        rt::check!(_cmp, v8_fatal, c"*map == obj1->map()");
        check!(!Map::is_dictionary_map(map.arrow().arrow().arrow()), c"!map->is_dictionary_map()");
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check_eq!(
            1,
            Map::number_of_own_descriptors(map.arrow().arrow().arrow()),
            c"1 == map->NumberOfOwnDescriptors()"
        );
        check!(
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .representation()
                .equals(expected_rep),
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = cmp_eq_impl_property_constness(
            expected_constness,
            DescriptorArray::get_details(Map::instance_descriptors(map.arrow().arrow().arrow()).arrow(), first)
                .constness(),
        );
        rt::check!(_cmp, v8_fatal, c"expected_constness == map->instance_descriptors()->GetDetails(first).constness()");
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field_plus_minus_zero(
        this: *mut Self,
        store_func_source: *const i8,
        store_repetitions: i32,
    ) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            store_func_source,
        );
        let minus_zero = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, -0.0),
        );
        let plus_zero = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(
            FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0),
        );
        // +0 and -0 are treated as not equal upon stores.
        let expected_field_constness = PropertyConstness::Mutable;
        Self::test_store_to_constant_field(
            this,
            store_func_source,
            minus_zero,
            plus_zero,
            Representation::double(),
            expected_field_constness,
            store_repetitions,
        );
    }

    #[inline]
    pub unsafe fn test_store_to_constant_field_nan(
        this: *mut Self,
        store_func_source: *const i8,
        store_repetitions: i32,
    ) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        WithInternalIsolateMixinTestWithContext::run_js(
            this as *mut WithInternalIsolateMixinTestWithContext,
            store_func_source,
        );
        let nan_bits: usize = 0x7FF8000000000001;
        let nan_double1 = bit_cast::<usize, f64>(&raw const nan_bits);
        let nan_double2 = bit_cast::<usize, f64>(&(nan_bits | 0x12300));
        check!(isnan_f64(nan_double1), c"std::isnan(nan_double1)");
        check!(isnan_f64(nan_double2), c"std::isnan(nan_double2)");
        let _cmp = cmp_ne_impl_f64(nan_double1, nan_double2);
        rt::check!(_cmp, v8_fatal, c"nan_double1 != nan_double2");
        let _cmp = cmp_ne_impl_usize(
            bit_cast::<f64, usize>(&raw const nan_double1),
            bit_cast::<f64, usize>(&raw const nan_double2),
        );
        rt::check!(_cmp, v8_fatal, c"base::bit_cast<uint64_t>(nan_double1) != base::bit_cast<uint64_t>(nan_double2)");
        let nan1 = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            nan_double1,
        ));
        let nan2 = Handle::<Object>::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            nan_double2,
        ));
        // NaNs with different bit patters are not treated as equal upon stores.
        Self::test_store_to_constant_field(
            this,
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestVtable {
            destroy: FieldTypeTrackingTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

//
// A set of tests for property reconfiguration that makes new transition tree
// branch.
//

pub unsafe fn reconfigure_property(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    modify_index: InternalIndex,
    new_kind: PropertyKind,
    new_attributes: PropertyAttributes,
    new_representation: Representation,
    new_field_type: DirectHandle<FieldType>,
) -> Handle<Map> {
    rt::local!(mu = MapUpdater::construct(isolate, map));
    MapUpdater::reconfigure_to_data_field(
        mu,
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

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let none_type = FieldType::none_with_isolate(isolate);
        let pair = DirectHandle::<AccessorPair>::from_handle(create_accessor_pair(isolate, true, true));
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        map = DirectHandle::<Map>::from_handle(Expectations::add_accessor_constant(expectations, map, NONE, pair));
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
        check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
        let first = InternalIndex::new(0);
        let new_map = DirectHandle::<Map>::from_handle(reconfigure_property(
            isolate,
            map,
            first,
            PropertyKind::Data,
            NONE,
            Representation::none(),
            none_type,
        ));
        // |map| did not change except marked unstable.
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check!(!Map::is_stable(map.arrow().arrow().arrow()), c"!map->is_stable()");
        check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
        // Property kind reconfiguration always makes the field mutable.
        Expectations::set_data_field_property_attributes(
            expectations,
            0,
            NONE,
            PropertyConstness::Mutable,
            Representation::none(),
            none_type,
        );
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
        check!(Map::is_stable(new_map.arrow().arrow().arrow()), c"new_map->is_stable()");
        check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
        let new_map2 = DirectHandle::<Map>::from_handle(reconfigure_property(
            isolate,
            map,
            first,
            PropertyKind::Data,
            NONE,
            Representation::none(),
            none_type,
        ));
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), new_map2.deref());
        rt::check!(_cmp, v8_fatal, c"*new_map == *new_map2");
        let value =
            DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
        let prepared_map = Map::prepare_for_data_property(isolate, new_map, first, PropertyConstness::Const, value);
        // None to Smi generalization is trivial, map does not change.
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), prepared_map.deref());
        rt::check!(_cmp, v8_fatal, c"*new_map == *prepared_map");
        Expectations::set_data_field_property_attributes(
            expectations,
            0,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        );
        check!(Map::is_stable(prepared_map.arrow().arrow().arrow()), c"prepared_map->is_stable()");
        check!(Expectations::check(expectations, prepared_map.deref()), c"expectations.Check(*prepared_map)");
        // Now create an object with |map|, migrate it to |prepared_map| and ensure
        // that the data property is uninitialized.
        let factory = Isolate::factory(isolate);
        let obj = DirectHandle::<JSObject>::from_handle(Factory::new_js_object_from_map(
            factory,
            map,
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::migrate_to_map(isolate, obj, prepared_map, 0);
        let index = FieldIndex::for_descriptor(prepared_map.deref(), first);
        check!(
            is_uninitialized_hole_object(JSObject::raw_fast_property_at(obj.arrow().arrow().arrow(), index).base),
            c"IsUninitializedHole(obj->RawFastPropertyAt(index))"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureAccessorToNonExistingDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    605,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest>::new_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTestVtable {
        destroy: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        WithInternalIsolateMixinTestWithContext::run_js(this as *mut WithInternalIsolateMixinTestWithContext, c"function getter() { return 1; };function setter() {};var o = {};Object.defineProperty(o, 'foo',                       { get: getter, set: setter,                         configurable: true, enumerable: true});".as_ptr());
        let foo_str = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"foo".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ));
        let obj_name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            factory,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ));
        let obj_value = DirectHandle::<Object>::from_handle(
            Object::get_property_isolate(
                isolate,
                DirectHandle::<UnionHeapNumberBigInt>::from_handle_js_global_object(Isolate::global_object(isolate)),
                DirectHandle::<Name>::from_direct_handle(obj_name),
            )
            .to_handle_checked(),
        );
        check!(is_js_object(obj_value.deref_object()), c"IsJSObject(*obj_value)");
        let obj = cast::<DirectHandle<Object>, DirectHandle<JSObject>, JSObject, Object>(obj_value);
        check_eq!(
            1,
            Map::number_of_own_descriptors(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"1 == obj->map()->NumberOfOwnDescriptors()"
        );
        let first = InternalIndex::new(0);
        check!(
            is_accessor_pair(DescriptorArray::get_strong_value(
                Map::instance_descriptors(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow())
                    .arrow(),
                first
            )),
            c"IsAccessorPair( obj->map()->instance_descriptors()->GetStrongValue(first))"
        );
        let value =
            DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::from_int(42).base), isolate);
        JSObject::set_own_property_ignore_attributes(
            obj,
            DirectHandle::<Name>::from_direct_handle(foo_str),
            value,
            NONE,
        )
        .check();
        // Check that the property contains |value|.
        check_eq!(
            1,
            Map::number_of_own_descriptors(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject).arrow()),
            c"1 == obj->map()->NumberOfOwnDescriptors()"
        );
        let index =
            FieldIndex::for_descriptor(HeapObject::map(obj.arrow().arrow().arrow() as *const HeapObject), first);
        let the_value = JSObject::raw_fast_property_at(obj.arrow().arrow().arrow(), index).base;
        check!(is_smi_object(the_value), c"IsSmi(the_value)");
        check_eq!(42, Smi::to_int(the_value), c"42 == Smi::ToInt(the_value)");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_heavy_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureAccessorToNonExistingDataFieldHeavy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest>::new_field_type_tracking_test_reconfigure_accessor_to_non_existing_data_field_heavy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ACCESSOR_TO_NON_EXISTING_DATA_FIELD_HEAVY_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        // This test checks that the LookupIterator machinery involved in
        // JSObject::set_own_property_ignore_attributes() does not try to migrate object
        // to a map with a property with None representation.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTestVtable {
        destroy: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigureAccessorToNonExistingDataFieldHeavyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

//
// A set of tests for field generalization case.
//

/// <Constness, Representation, FieldType> data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRFTData {
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub type_: DirectHandle<FieldType>,
}

pub unsafe fn create_dummy_optimized_code(isolate: *mut Isolate) -> Handle<Code> {
    let mut buffer = rt::room!([u8; 1]);
    let mut desc = CodeDesc::new();
    desc.buffer = &raw mut buffer as *mut u8;
    desc.buffer_size = arraysize_2!(buffer);
    desc.instr_size = arraysize_2!(buffer);
    {
        rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::TURBOFAN_JS));
        CodeBuilder::build(CodeBuilder::set_deoptimization_data(
            CodeBuilder::set_empty_source_position_table(CodeBuilder::set_is_turbofanned(t)),
            DeoptimizationData::empty(isolate),
        ))
    }
}

pub unsafe fn check_code_object_for_deopt(
    from: *const CRFTData,
    expected: *const CRFTData,
    code_field_type: DirectHandle<Code>,
    code_field_repr: DirectHandle<Code>,
    code_field_const: DirectHandle<Code>,
    expected_deopt: bool,
) {
    if !FieldType::equals((*from).type_.deref_field_type(), (*expected).type_.deref_field_type()) {
        check_eq_4!(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_type.arrow().arrow().arrow()),
            c"expected_deopt == code_field_type->marked_for_deoptimization()"
        );
    } else {
        check!(
            !Code::marked_for_deoptimization(code_field_type.arrow().arrow().arrow()),
            c"!code_field_type->marked_for_deoptimization()"
        );
    }
    if !(*from).representation.equals((*expected).representation) {
        check_eq_4!(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_repr.arrow().arrow().arrow()),
            c"expected_deopt == code_field_repr->marked_for_deoptimization()"
        );
    } else {
        check!(
            !Code::marked_for_deoptimization(code_field_repr.arrow().arrow().arrow()),
            c"!code_field_repr->marked_for_deoptimization()"
        );
    }
    if !code_field_const.is_null() {
        if (*from).constness != (*expected).constness {
            check_eq_4!(
                expected_deopt,
                Code::marked_for_deoptimization(code_field_const.arrow().arrow().arrow()),
                c"expected_deopt == code_field_const->marked_for_deoptimization()"
            );
        } else {
            check!(
                !Code::marked_for_deoptimization(code_field_const.arrow().arrow().arrow()),
                c"!code_field_const->marked_for_deoptimization()"
            );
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
///
pub unsafe fn test_generalize_field_i32(
    isolate: *mut Isolate,
    detach_property_at_index: i32,
    property_index: i32,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    let any_type = FieldType::any_with_isolate(isolate);
    check!(
        detach_property_at_index >= -1 && detach_property_at_index < PROP_COUNT,
        c"detach_property_at_index >= -1 && detach_property_at_index < kPropCount"
    );
    let _cmp = cmp_lt_impl(property_index, PROP_COUNT);
    rt::check!(_cmp, v8_fatal, c"property_index < kPropCount");
    check_ne!(detach_property_at_index, property_index, c"detach_property_at_index != property_index");
    let is_detached_map = detach_property_at_index >= 0;
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    let mut detach_point_map = DirectHandle::<Map>::new();
    for i in 0..PROP_COUNT {
        if i == property_index {
            map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations,
                map,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        } else {
            map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations,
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
    check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
    check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    if is_detached_map {
        detach_point_map = DirectHandle::<Map>::from_handle(reconfigure_property(
            isolate,
            detach_point_map,
            InternalIndex::new(detach_property_at_index as usize),
            PropertyKind::Data,
            NONE,
            Representation::double(),
            any_type,
        ));
        Expectations::set_data_field(
            expectations,
            detach_property_at_index,
            PropertyConstness::Const,
            Representation::double(),
            any_type,
        );
        check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
        check!(
            Expectations::check_with_expected_nof(
                expectations,
                detach_point_map.deref(),
                Map::number_of_own_descriptors(detach_point_map.arrow().arrow().arrow())
            ),
            c"expectations.Check(*detach_point_map, detach_point_map->NumberOfOwnDescriptors())"
        );
    }
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle::<Map>::with_object(
        Map::find_field_owner(map.arrow().arrow().arrow(), InternalIndex::new(property_index as usize)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(
        !Code::marked_for_deoptimization(code_field_type.arrow().arrow()),
        c"!code_field_type->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_repr.arrow().arrow()),
        c"!code_field_repr->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let new_map = DirectHandle::<Map>::from_handle(reconfigure_property(
        isolate,
        map,
        InternalIndex::new(property_index as usize),
        PropertyKind::Data,
        NONE,
        (*to).representation,
        (*to).type_,
    ));
    Expectations::set_data_field(
        expectations,
        property_index,
        (*expected).constness,
        (*expected).representation,
        (*expected).type_,
    );
    check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
    check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
    let should_deopt: bool = if is_detached_map {
        check!(!Map::is_stable(map.arrow().arrow().arrow()), c"!map->is_stable()");
        check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
        check_ne_3!(map.deref(), new_map.deref(), c"*map != *new_map");
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency)
            && !Map::is_deprecated(field_owner.arrow().arrow())
    } else if matches!(expected_alert, ChangeAlertMechanism::Deprecation) {
        check!(!Map::is_stable(map.arrow().arrow().arrow()), c"!map->is_stable()");
        check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
        check!(Map::is_deprecated(field_owner.arrow().arrow()), c"field_owner->is_deprecated()");
        false
    } else {
        check!(!Map::is_deprecated(field_owner.arrow().arrow()), c"!field_owner->is_deprecated()");
        // Map did not change, must be left stable.
        rt::check!(Map::is_stable(map.arrow().arrow().arrow()), v8_fatal, c"map->is_stable()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map.deref(), new_map.deref());
        rt::check!(_cmp, v8_fatal, c"*map == *new_map");
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency)
    };
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::<Code>::from_handle(code_field_type),
        DirectHandle::<Code>::from_handle(code_field_repr),
        DirectHandle::<Code>::from_handle(code_field_const),
        should_deopt,
    );
    // Check that all previous maps are not stable.
    let mut tmp = new_map.deref();
    loop {
        let back = TaggedObject::from_tagged_impl(Map::get_back_pointer(tmp.arrow()).base);
        if is_undefined_object(back) {
            break;
        }
        tmp = cast::<TaggedObject, Tagged<Map>, Map, Object>(back);
        check!(!Map::is_stable(tmp.arrow()), c"!tmp->is_stable()");
    }
    // Update all deprecated maps and check that they are now the same.
    let updated_map = Map::update(isolate, map);
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), updated_map.deref());
    rt::check!(_cmp, v8_fatal, c"*new_map == *updated_map");
    check_migration_target(isolate, map.deref(), updated_map.deref());
}

pub unsafe fn test_generalize_field(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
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
            *(&raw mut indices as *mut i32).offset(i as isize),
            from,
            to,
            expected,
            expected_alert,
        );
        i += 1;
    }
    if !(*from).representation.is_none() {
        // Check the cases when the map being reconfigured is NOT a part of the
        // transition tree. "None -> anything" representation changes make sense
        // only for "attached" maps.
        let mut indices2: [i32; 2] = [0, PROP_COUNT - 1];
        let mut i: i32 = 0;
        while i < arraysize_2!(indices2) {
            test_generalize_field_i32(
                isolate,
                *(&raw mut indices2 as *mut i32).offset(i as isize),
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
        test_generalize_field_i32(
            isolate,
            -1,
            2,
            &raw const data,
            &raw const data,
            &raw const data,
            ChangeAlertMechanism::NoAlert,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        test_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_smi_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    917,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest>::new_field_type_tracking_test_generalize_smi_field_to_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeSmiFieldToDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_smi_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    929,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest>::new_field_type_tracking_test_generalize_smi_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeSmiFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_double_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    943,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest>::new_field_type_tracking_test_generalize_double_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeDoubleFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_heap_object_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    958,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest>,
                >(TestFactoryImplVtable::<
                    FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest,
                >::new_field_type_tracking_test_generalize_heap_object_field_to_tagged_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeHeapObjectFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        current_type = expected_type;
        new_type = FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            ChangeAlertMechanism::NoAlert,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_heap_object_field_to_heap_object_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeHeapObjectFieldToHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    973,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest>::new_field_type_tracking_test_generalize_heap_object_field_to_heap_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_HEAP_OBJECT_FIELD_TO_HEAP_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeHeapObjectFieldToHeapObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> Smi representation change is trivial.
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_smi_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeNoneFieldToSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1005,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest>::new_field_type_tracking_test_generalize_none_field_to_smi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToSmiTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeNoneFieldToSmiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> Double representation change is NOT trivial.
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeNoneFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1019,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest>::new_field_type_tracking_test_generalize_none_field_to_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_DOUBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeNoneFieldToDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let none_type = FieldType::none_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        // None -> HeapObject representation change is trivial.
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_heap_object_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeNoneFieldToHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1033,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest>::new_field_type_tracking_test_generalize_none_field_to_heap_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_HEAP_OBJECT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeNoneFieldToHeapObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let none_type = FieldType::none_with_isolate(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        // None -> HeapObject representation change is trivial.
        test_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::none(),
                type_: none_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_none_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeNoneFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1048,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest>::new_field_type_tracking_test_generalize_none_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_NONE_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeNoneFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

//
// A set of tests for field generalization case with Accessor properties.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let pair = DirectHandle::<AccessorPair>::from_handle(create_accessor_pair(isolate, true, true));
        let accessor_prop = PROP_COUNT / 2;
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        for i in 0..PROP_COUNT {
            if i == accessor_prop {
                map = DirectHandle::<Map>::from_handle(Expectations::add_accessor_constant(
                    expectations,
                    map,
                    NONE,
                    pair,
                ));
            } else {
                map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                    expectations,
                    map,
                    NONE,
                    PropertyConstness::Mutable,
                    Representation::smi(),
                    any_type,
                ));
            }
        }
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
        check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
        // Create new maps by generalizing representation of propX field.
        let mut maps = ArrayMap::new_2();
        for i in 0..PROP_COUNT {
            if i == accessor_prop {
                // Skip accessor property reconfiguration.
                *ArrayMap::index(&raw mut maps, i as usize) = *ArrayMap::index(&raw mut maps, (i - 1) as usize);
                continue;
            }
            let new_map = DirectHandle::<Map>::from_handle(reconfigure_property(
                isolate,
                map,
                InternalIndex::new(i as usize),
                PropertyKind::Data,
                NONE,
                Representation::double(),
                any_type,
            ));
            *ArrayMap::index(&raw mut maps, i as usize) = new_map;
            Expectations::set_data_field(
                expectations,
                i,
                PropertyConstness::Mutable,
                Representation::double(),
                any_type,
            );
            check!(!Map::is_stable(map.arrow().arrow().arrow()), c"!map->is_stable()");
            check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
            check_ne_3!(map.deref(), new_map.deref(), c"*map != *new_map");
            check!(
                i == 0
                    || Map::is_deprecated((*ArrayMap::index(&raw mut maps, (i - 1) as usize)).arrow().arrow().arrow()),
                c"i == 0 || maps[i - 1]->is_deprecated()"
            );
            check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
            check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
        }
        let active_map = *ArrayMap::index(&raw mut maps, (PROP_COUNT - 1) as usize);
        check!(!Map::is_deprecated(active_map.arrow().arrow().arrow()), c"!active_map->is_deprecated()");
        // Update all deprecated maps and check that they are now the same.
        let mut updated_map = Map::update(isolate, map);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(active_map.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*active_map == *updated_map");
        check_migration_target(isolate, map.deref(), updated_map.deref());
        for i in 0..PROP_COUNT {
            updated_map = Map::update(isolate, *ArrayMap::index(&raw mut maps, i as usize));
            let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(active_map.deref(), updated_map.deref());
            rt::check!(_cmp, v8_fatal, c"*active_map == *updated_map");
            check_migration_target(isolate, (*ArrayMap::index(&raw mut maps, i as usize)).deref(), updated_map.deref());
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_generalize_field_with_accessor_properties_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GeneralizeFieldWithAccessorProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1066,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            UniquePtrFieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest>::new_field_type_tracking_test_generalize_field_with_accessor_properties_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_GENERALIZE_FIELD_WITH_ACCESSOR_PROPERTIES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        //
        // A set of tests for field generalization case with Accessor properties.
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTestVtable {
        destroy: FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestGeneralizeFieldWithAccessorPropertiesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

//
// A set of tests for attribute reconfiguration case.
//

/// This test ensures that field generalization is correctly propagated from one
/// branch of transition tree (|map2|) to another (|map|).
///
///             + - p2B - p3 - p4: |map2|
///             |
///  {} - p0 - p1 - p2A - p3 - p4: |map|
///
/// where "p2A" and "p2B" differ only in the attributes.
///
pub unsafe fn test_reconfigure_data_field_attribute_generalize_field(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT {
        map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            expectations,
            map,
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        ));
    }
    check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
    check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let split_prop = PROP_COUNT / 2;
    rt::local!(expectations2 = Expectations::construct(isolate));
    let mut map2 = initial_map;
    for _ in 0..split_prop {
        map2 = Expectations::follow_data_transition(
            expectations2,
            map2,
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
        expectations2,
        map2,
        READ_ONLY,
        (*to).constness,
        (*to).representation,
        (*to).type_,
    ));
    for _ in split_prop + 1..PROP_COUNT {
        map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            expectations2,
            map2,
            NONE,
            (*to).constness,
            (*to).representation,
            (*to).type_,
        ));
    }
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check!(Map::is_stable(map2.arrow().arrow().arrow()), c"map2->is_stable()");
    check!(Expectations::check(expectations2, map2.deref()), c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let code_src_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle::<Map>::with_object(
        Map::find_field_owner(map.arrow().arrow().arrow(), InternalIndex::new(split_prop as usize)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    let field_owner = Handle::<Map>::with_object(
        Map::find_field_owner(map2.arrow().arrow().arrow(), InternalIndex::new(split_prop as usize)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_src_field_const,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(
        !Code::marked_for_deoptimization(code_field_type.arrow().arrow()),
        c"!code_field_type->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_repr.arrow().arrow()),
        c"!code_field_repr->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
        c"!code_field_const->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_src_field_const.arrow().arrow()),
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be mosly left unchanged but marked unstable and if the
    // source property was constant it should also be transitioned to kMutable.
    check!(!Map::is_stable(map2.arrow().arrow().arrow()), c"!map2->is_stable()");
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check_ne_3!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(
        !Code::marked_for_deoptimization(code_src_field_const.arrow().arrow()),
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    check!(Expectations::check(expectations2, map2.deref()), c"expectations2.Check(*map2)");
    for i in split_prop..PROP_COUNT {
        Expectations::set_data_field(
            expectations,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
    }
    if matches!(expected_alert, ChangeAlertMechanism::Deprecation) {
        // |map| should be deprecated and |new_map| should match new expectations.
        check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
        check!(
            !Code::marked_for_deoptimization(code_field_type.arrow().arrow()),
            c"!code_field_type->marked_for_deoptimization()"
        );
        check!(
            !Code::marked_for_deoptimization(code_field_repr.arrow().arrow()),
            c"!code_field_repr->marked_for_deoptimization()"
        );
        check!(
            !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
            c"!code_field_const->marked_for_deoptimization()"
        );
        check_ne_3!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
        check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::update(isolate, map);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*new_map == *updated_map");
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
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map.deref(), new_map.deref());
        rt::check!(_cmp, v8_fatal, c"*map == *new_map");
        let expect_deopt = matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency);
        check_code_object_for_deopt(
            from,
            expected,
            DirectHandle::<Code>::from_handle(code_field_type),
            DirectHandle::<Code>::from_handle(code_field_repr),
            DirectHandle::<Code>::from_handle(code_field_const),
            expect_deopt,
        );
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
        check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
        let updated_map = Map::update(isolate, map);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*new_map == *updated_map");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            ChangeAlertMechanism::Deprecation,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_double_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTestVtable {
            destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToDoubleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1297,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_smi_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTestVtable {
            destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeSmiFieldToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_double_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1330,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_double_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTestVtable {
            destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeDoubleFieldToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            ChangeAlertMechanism::NoAlert,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            ChangeAlertMechanism::NoAlert,
        );
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            ChangeAlertMechanism::NoAlert,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_obj_field_to_heap_obj_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_obj_field_to_heap_obj_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjFieldToHeapObjTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_data_field_attribute_generalize_field(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
            ChangeAlertMechanism::FieldOwnerDependency,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_object_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(
            t_4,
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest
        );
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_generalize_heap_object_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeGeneralizeHeapObjectFieldToTaggedTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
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
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        // |map| was not reconfigured, therefore it should stay stable.
        check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map.deref(), new_map.deref());
        rt::check!(_cmp, v8_fatal, c"*map == *new_map");
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
        check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::update(isolate, map);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*new_map == *updated_map");
    }
}

pub trait Check: Sized {
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    );
}

impl Check for CheckSameMap {
    #[inline(always)]
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        CheckSameMap::check(this, isolate, map, new_map, expectations)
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
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check_ne_3!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
        check!(Map::is_stable(new_map.arrow().arrow().arrow()), c"new_map->is_stable()");
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
    }
}

impl Check for CheckUnrelated {
    #[inline(always)]
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        CheckUnrelated::check(this, isolate, map, new_map, expectations)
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
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check_ne_3!(map.deref(), new_map.deref(), c"*map != *new_map");
        check!(
            is_undefined(Map::get_back_pointer(new_map.arrow().arrow().arrow())),
            c"IsUndefined(new_map->GetBackPointer())"
        );
        check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
        check!(
            Expectations::check_normalized(expectations, new_map.deref()),
            c"expectations.CheckNormalized(*new_map)"
        );
    }
}

impl Check for CheckNormalize {
    #[inline(always)]
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        CheckNormalize::check(this, isolate, map, new_map, expectations)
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
///
pub unsafe fn test_reconfigure_property_custom_property_after_target_map_2<TestConfig: Copy, Checker: Copy>(
    isolate: *mut Isolate,
    config: *mut TestConfig,
    checker: *mut Checker,
) where
    TestConfig: AddPropertyAtBranch_2 + UpdateExpectations,
    Checker: Check,
{
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
    check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = <TestConfig as AddPropertyAtBranch_2>::add_property_at_branch(config, 1, &raw mut expectations1, map1);
    for _ in custom_prop_index + 1..PROP_COUNT {
        map1 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map1.arrow().arrow().arrow()), c"!map1->is_deprecated()");
    check!(Map::is_stable(map1.arrow().arrow().arrow()), c"map1->is_stable()");
    check!(Expectations::check(&raw const expectations1, map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = <TestConfig as AddPropertyAtBranch_2>::add_property_at_branch(config, 2, &raw mut expectations2, map2);
    for _ in custom_prop_index + 1..PROP_COUNT {
        map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check!(Map::is_stable(map2.arrow().arrow().arrow()), c"map2->is_stable()");
    check!(Expectations::check(&raw const expectations2, map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!Map::is_stable(map2.arrow().arrow().arrow()), c"!map2->is_stable()");
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check_ne_3!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(Expectations::check(&raw const expectations2, map2.deref()), c"expectations2.Check(*map2)");
    <TestConfig as UpdateExpectations>::update_expectations(config, custom_prop_index, &raw mut expectations1);
    <Checker as Check>::check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn test_reconfigure_property_custom_property_after_target_map<TestConfig: Copy, Checker: Copy>(
    isolate: *mut Isolate,
    config: *mut TestConfig,
    checker: *mut Checker,
) where
    TestConfig: AddPropertyAtBranch,
    Checker: Check,
{
    let any_type = FieldType::any_with_isolate(isolate);
    let custom_prop_index = PROP_COUNT - 2;
    rt::local!(expectations = Expectations::construct(isolate));
    let split_prop: i32 = 2;
    check_lt!(split_prop, custom_prop_index, c"kSplitProp < kCustomPropIndex");
    let constness = PropertyConstness::Mutable;
    let representation = Representation::smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..split_prop {
        map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
    check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in split_prop..custom_prop_index {
        map1 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = <TestConfig as AddPropertyAtBranch>::add_property_at_branch(config, 1, &raw mut expectations1, map1);
    for _ in custom_prop_index + 1..PROP_COUNT {
        map1 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map1.arrow().arrow().arrow()), c"!map1->is_deprecated()");
    check!(Map::is_stable(map1.arrow().arrow().arrow()), c"map1->is_stable()");
    check!(Expectations::check(&raw const expectations1, map1.deref()), c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in split_prop + 1..custom_prop_index {
        map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = <TestConfig as AddPropertyAtBranch>::add_property_at_branch(config, 2, &raw mut expectations2, map2);
    for _ in custom_prop_index + 1..PROP_COUNT {
        map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check!(Map::is_stable(map2.arrow().arrow().arrow()), c"map2->is_stable()");
    check!(Expectations::check(&raw const expectations2, map2.deref()), c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::from_handle(MapUpdater::reconfigure_existing_property(
        isolate,
        map2,
        InternalIndex::new(split_prop as usize),
        PropertyKind::Data,
        NONE,
        PropertyConstness::Const,
    ));
    // |map2| should be left unchanged but marked unstable.
    check!(!Map::is_stable(map2.arrow().arrow().arrow()), c"!map2->is_stable()");
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check_ne_3!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(Expectations::check(&raw const expectations2, map2.deref()), c"expectations2.Check(*map2)");
    <Checker as Check>::check(checker, isolate, map1, new_map, &raw const expectations1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config =
            FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig::new(
                isolate,
            );
        // Two branches are "compatible" so the |map1| should NOT be deprecated.
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map::<
            FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig,
            CheckSameMap,
        >(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_same_data_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1618,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_same_data_constant_after_target_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig {
    pub js_func: Handle<JSFunction>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func: Handle::<JSFunction>::new() };
        let factory = Isolate::factory(isolate);
        this.js_func = Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        // Add the same data constant property at both transition tree branches.
        Expectations::add_data_constant(
            expectations,
            map,
            NONE,
            DirectHandle::<JSFunction>::from_handle((*this).js_func),
        )
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_DATA_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestVtable {
            destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait AddPropertyAtBranch: Sized {
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map>;
}

impl AddPropertyAtBranch
    for FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeSameDataConstantAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map_2::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig, CheckSameMap>(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_data_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1649);
            t_2.live()
        }, get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1649), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1649), UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_data_field_after_target_map_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    pub js_func1: Handle<JSFunction>,
    pub js_func2: Handle<JSFunction>,
    pub function_type: DirectHandle<FieldType>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            js_func1: Handle::<JSFunction>::new(),
            js_func2: Handle::<JSFunction>::new(),
            function_type: DirectHandle::<FieldType>::new(),
        };
        let factory = Isolate::factory(isolate);
        let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        ));
        let sloppy_map = DirectHandle::<Map>::from_handle(Map::copy_initial_map(
            isolate,
            DirectHandle::<Map>::from_handle(Isolate::function_map(isolate)),
        ));
        let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            factory,
            MaybeDirectHandle::<String>::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        this.function_type = FieldType::class_direct_handle(sloppy_map, isolate);
        check!(Map::is_stable(sloppy_map.arrow().arrow().arrow()), c"sloppy_map->is_stable()");
        {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            this.js_func1 = JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, sloppy_map));
        }
        {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            this.js_func2 = JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, sloppy_map));
        }
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        let js_func = DirectHandle::<JSFunction>::from_handle(*if branch_id == 1 {
            &raw mut (*this).js_func1
        } else {
            &raw mut (*this).js_func2
        });
        Expectations::add_data_constant(expectations, map, NONE, js_func)
    }

    #[inline]
    pub unsafe fn update_expectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        Expectations::set_data_field(
            expectations,
            property_index,
            PropertyConstness::Const,
            Representation::heap_object(),
            (*this).function_type,
        );
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub trait AddPropertyAtBranch_2: Sized {
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map>;
}

impl AddPropertyAtBranch_2
    for FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

pub trait UpdateExpectations: Sized {
    unsafe fn update_expectations(this: *mut Self, property_index: i32, expectations: *mut Expectations);
}

impl UpdateExpectations
    for FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn update_expectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::update_expectations(this, property_index, expectations)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        test_reconfigure_property_custom_property_after_target_map::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig, CheckUnrelated>(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_acc_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1699);
            t_2.live()
        }, get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1699), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1699), UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_data_constant_to_acc_constant_after_target_map_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig
{
    pub js_func: Handle<JSFunction>,
    pub pair: Handle<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func: Handle::<JSFunction>::new(), pair: Handle::<AccessorPair>::new() };
        let factory = Isolate::factory(isolate);
        this.js_func = Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            Expectations::add_data_constant(
                expectations,
                map,
                NONE,
                DirectHandle::<JSFunction>::from_handle((*this).js_func),
            )
        } else {
            DirectHandle::<Map>::from_handle(Expectations::add_accessor_constant(
                expectations,
                map,
                NONE,
                DirectHandle::<AccessorPair>::from_handle((*this).pair),
            ))
        }
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_DATA_CONSTANT_TO_ACC_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl AddPropertyAtBranch
    for FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeDataConstantToAccConstantAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        test_reconfigure_property_custom_property_after_target_map::<
            FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig,
            CheckSameMap,
        >(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_same_accessor_constant_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(
            t_4,
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest
        );
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1733,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest::release(
                {
                    *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_same_accessor_constant_after_target_map_test());
                    t_4.live()
                },
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig {
    pub pair: Handle<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair: Handle::<AccessorPair>::new() };
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        // Add the same accessor constant property at both transition tree
        // branches.
        DirectHandle::from_handle(Expectations::add_accessor_constant(
            expectations,
            map,
            NONE,
            DirectHandle::<AccessorPair>::from_handle((*this).pair),
        ))
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_SAME_ACCESSOR_CONSTANT_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl AddPropertyAtBranch
    for FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeSameAccessorConstantAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        if IS_ACCESSOR_FIELD_SUPPORTED {
            let mut checker = rt::room!(CheckSameMap);
            test_reconfigure_property_custom_property_after_target_map_2::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig, CheckSameMap>(isolate, &raw mut config, &raw mut checker);
        } else {
            // Currently we have a normalize case.
            let mut checker = rt::room!(CheckNormalize);
            test_reconfigure_property_custom_property_after_target_map_2::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig, CheckNormalize>(isolate, &raw mut config, &raw mut checker);
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_acc_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1763);
            t_2.live()
        }, get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1763), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1763), UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_acc_field_after_target_map_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig {
    pub pair1: Handle<AccessorPair>,
    pub pair2: Handle<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair1: Handle::<AccessorPair>::new(), pair2: Handle::<AccessorPair>::new() };
        this.pair1 = create_accessor_pair(isolate, true, true);
        this.pair2 = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        let pair = DirectHandle::<AccessorPair>::from_handle(*if branch_id == 1 {
            &raw mut (*this).pair1
        } else {
            &raw mut (*this).pair2
        });
        DirectHandle::from_handle(Expectations::add_accessor_constant(expectations, map, NONE, pair))
    }

    #[inline]
    pub unsafe fn update_expectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        if IS_ACCESSOR_FIELD_SUPPORTED {
            Expectations::set_accessor_field(expectations, property_index);
        } else {
            // Currently we have a normalize case and ACCESSOR property becomes
            // ACCESSOR_CONSTANT.
            Expectations::set_accessor_constant(
                expectations,
                property_index,
                DirectHandle::<AccessorPair>::from_handle((*this).pair2),
            );
        }
    }
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_ACC_FIELD_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl AddPropertyAtBranch_2
    for FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

impl UpdateExpectations
    for FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn update_expectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToAccFieldAfterTargetMapTestTestBodyTestConfig::update_expectations(this, property_index, expectations)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config = FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        test_reconfigure_property_custom_property_after_target_map::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig, CheckUnrelated>(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_data_field_after_target_map_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(t.live(), c"ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 1807);
            t_2.live()
        }, get_type_id_field_type_tracking_test(), SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1807), SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(), 1807), UniquePtrFieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest>::new_field_type_tracking_test_reconfigure_data_field_attribute_acc_constant_to_data_field_after_target_map_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    pub isolate: *mut Isolate,
    pub pair: Handle<AccessorPair>,
}

impl FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate, pair: Handle::<AccessorPair>::new() };
        this.pair = create_accessor_pair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        check!(branch_id == 1 || branch_id == 2, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            DirectHandle::<Map>::from_handle(Expectations::add_accessor_constant(
                expectations,
                map,
                NONE,
                DirectHandle::<AccessorPair>::from_handle((*this).pair),
            ))
        } else {
            let any_type = FieldType::any_with_isolate((*this).isolate);
            DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations,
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
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_DATA_FIELD_ATTRIBUTE_ACC_CONSTANT_TO_DATA_FIELD_AFTER_TARGET_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestVtable { destroy: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest::destroy, delete: |p0| unsafe {
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTest::test_body, setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

impl AddPropertyAtBranch
    for FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig
{
    #[inline(always)]
    unsafe fn add_property_at_branch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        FieldTypeTrackingTestReconfigureDataFieldAttributeAccConstantToDataFieldAfterTargetMapTestTestBodyTestConfig::add_property_at_branch(this, branch_id, expectations, map)
    }
}

//
// A set of tests for elements kind reconfiguration case.
//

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
///
pub unsafe fn test_reconfigure_elements_kind_generalize_field_in_place(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
) {
    rt::local!(expectations = Expectations::construct_with_elements_kind(isolate, ElementsKind::PACKED_SMI_ELEMENTS));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = Factory::new_contextful_map_for_current_context(
        Isolate::factory(isolate),
        instance_types::JS_ARRAY_TYPE,
        JSArray::HEADER_SIZE,
        ElementsKind::PACKED_SMI_ELEMENTS,
        0,
        AllocationType::Map,
    );
    Map::set_constructor(
        initial_map.arrow().arrow(),
        TaggedObject::from_tagged_impl(Isolate::object_function(isolate).deref().base.base),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    let mut map = initial_map;
    map = Expectations::as_elements_kind(expectations, map, ElementsKind::PACKED_ELEMENTS);
    for _ in 0..PROP_COUNT {
        map = Expectations::add_data_field(
            expectations,
            DirectHandle::<Map>::from_handle(map),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    check!(!Map::is_deprecated(map.arrow().arrow()), c"!map->is_deprecated()");
    check!(Map::is_stable(map.arrow().arrow()), c"map->is_stable()");
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kDiffProp|
    // has different attributes), initialize expectations.
    let diff_prop = PROP_COUNT / 2;
    rt::local!(expectations2 = Expectations::construct_with_elements_kind(isolate, ElementsKind::PACKED_SMI_ELEMENTS));
    let mut map2 = DirectHandle::<Map>::from_handle(initial_map);
    for i in 0..PROP_COUNT {
        if i == diff_prop {
            map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations2,
                map2,
                NONE,
                (*to).constness,
                (*to).representation,
                (*to).type_,
            ));
        } else {
            map2 = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations2,
                map2,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        }
    }
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check!(Map::is_stable(map2.arrow().arrow().arrow()), c"map2->is_stable()");
    check!(Expectations::check(expectations2, map2.deref()), c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle::<Map>::with_object(
        Map::find_field_owner(map.arrow().arrow(), InternalIndex::new(diff_prop as usize)),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(
        !Code::marked_for_deoptimization(code_field_type.arrow().arrow()),
        c"!code_field_type->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_repr.arrow().arrow()),
        c"!code_field_repr->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Reconfigure elements kinds of |map2|, which should generalize
    // representations in |map|.
    let new_map: DirectHandle<Map> = {
        rt::local!(t = MapUpdater::construct(isolate, map2));
        MapUpdater::reconfigure_elements_kind(t, ElementsKind::PACKED_ELEMENTS)
    };
    // |map2| should be left unchanged but marked unstable.
    check!(!Map::is_stable(map2.arrow().arrow().arrow()), c"!map2->is_stable()");
    check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
    check_ne_3!(map2.deref(), new_map.deref(), c"*map2 != *new_map");
    check!(Expectations::check(expectations2, map2.deref()), c"expectations2.Check(*map2)");
    // In case of in-place generalization |map| should be returned as a result of
    // the elements kind reconfiguration, respective field types should be
    // generalized and respective code dependencies should be invalidated.
    // |map| should be NOT deprecated and it should match new expectations.
    Expectations::set_data_field(
        expectations,
        diff_prop,
        (*expected).constness,
        (*expected).representation,
        (*expected).type_,
    );
    check!(!Map::is_deprecated(map.arrow().arrow()), c"!map->is_deprecated()");
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map.deref(), new_map.deref());
    rt::check!(_cmp, v8_fatal, c"*map == *new_map");
    check_eq_4!(
        is_generalizable_to_property_constness((*to).constness, (*from).constness),
        !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
        c"IsGeneralizableTo(to.constness, from.constness) == !code_field_const->marked_for_deoptimization()"
    );
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::<Code>::from_handle(code_field_type),
        DirectHandle::<Code>::from_handle(code_field_repr),
        DirectHandle::<Code>::new(),
        false,
    );
    check!(!Map::is_deprecated(new_map.arrow().arrow().arrow()), c"!new_map->is_deprecated()");
    check!(Expectations::check(expectations, new_map.deref()), c"expectations.Check(*new_map)");
    let updated_map = Map::update(isolate, DirectHandle::<Map>::from_handle(map));
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map.deref(), updated_map.deref());
    rt::check!(_cmp, v8_fatal, c"*new_map == *updated_map");
    // Ensure Map::find_elements_kind_transitioned_map() is able to find the
    // transitioned map.
    let mut map_list: [DirectHandle<Map>; 1] = [updated_map];
    let transitioned_map = Map::find_elements_kind_transitioned_map(
        map2.arrow().arrow().arrow(),
        isolate,
        <span<DirectHandle<Map>>>::from_arr_array_ref::<1>(&raw mut map_list),
        ConcurrencyMode::Synchronous,
    );
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(updated_map.deref(), transitioned_map);
    rt::check!(_cmp, v8_fatal, c"*updated_map == transitioned_map");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_double_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureElementsKind_GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1957,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest,
                        >::new_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_double_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_DOUBLE_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTestVtable {
        destroy: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_tagged_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureElementsKind_GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1984,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest,
                        >::new_field_type_tracking_test_reconfigure_elements_kind_generalize_smi_field_to_tagged_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_SMI_FIELD_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigureElementsKindGeneralizeSmiFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::double(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_double_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureElementsKind_GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2013,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<
                        FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest,
                    >,
                >(
                    TestFactoryImplVtable::<
                        FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest,
                    >::new_field_type_tracking_test_reconfigure_elements_kind_generalize_double_field_to_tagged_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_DOUBLE_FIELD_TO_TAGGED_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTestVtable {
        destroy: FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigureElementsKindGeneralizeDoubleFieldToTaggedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let mut current_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: current_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: expected_type,
            },
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: new_type,
            },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: any_type,
            },
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_obj_field_to_heap_obj_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2044,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_obj_field_to_heap_obj_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJ_FIELD_TO_HEAP_OBJ_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTestVtable {
            destroy: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjFieldToHeapObjTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value_type =
            FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Const,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
        test_reconfigure_elements_kind_generalize_field_in_place(
            isolate,
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::heap_object(),
                type_: value_type,
            },
            &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
            &CRFTData {
                constness: PropertyConstness::Mutable,
                representation: Representation::tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_object_field_to_tagged_test_test_info()
 {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2119,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            UniquePtrFieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest>::new_field_type_tracking_test_reconfigure_elements_kind_generalize_heap_object_field_to_tagged_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_ELEMENTS_KIND_GENERALIZE_HEAP_OBJECT_FIELD_TO_TAGGED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTestVtable {
            destroy: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest::destroy,
            delete: |p0| unsafe {
                FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FieldTypeTrackingTestReconfigureElementsKindGeneralizeHeapObjectFieldToTaggedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

//
// A set of tests checking split map deprecation.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        rt::local!(expectations = Expectations::construct(isolate));
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
        let mut map = initial_map;
        for _ in 0..PROP_COUNT {
            map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
                expectations,
                map,
                NONE,
                PropertyConstness::Mutable,
                Representation::smi(),
                any_type,
            ));
        }
        check!(!Map::is_deprecated(map.arrow().arrow().arrow()), c"!map->is_deprecated()");
        check!(Map::is_stable(map.arrow().arrow().arrow()), c"map->is_stable()");
        // Generalize representation of property at index |kSplitProp|.
        let split_prop = PROP_COUNT / 2;
        let mut split_map = DirectHandle::<Map>::new();
        let mut map2 = initial_map;
        for i in 0..split_prop + 1 {
            if i == split_prop {
                split_map = map2;
            }
            let name = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_name(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"prop".as_ptr(), i);
            let target = MaybeDirectHandle::<Map>::from_maybe_handle(TransitionsAccessor::search_transition_isolate(
                isolate,
                map2,
                <Tagged<Name>>::from_tagged::<String>(name.deref()),
                PropertyKind::Data,
                NONE,
            ));
            check!(!target.is_null(), c"!target.is_null()");
            map2 = target.to_handle_checked();
        }
        map2 = DirectHandle::<Map>::from_handle(reconfigure_property(
            isolate,
            map2,
            InternalIndex::new(split_prop as usize),
            PropertyKind::Data,
            NONE,
            Representation::double(),
            any_type,
        ));
        Expectations::set_data_field(
            expectations,
            split_prop,
            PropertyConstness::Mutable,
            Representation::double(),
            any_type,
        );
        check!(
            Expectations::check_with_expected_nof(expectations, split_map.deref(), split_prop),
            c"expectations.Check(*split_map, kSplitProp)"
        );
        check!(
            Expectations::check_with_expected_nof(expectations, map2.deref(), split_prop + 1),
            c"expectations.Check(*map2, kSplitProp + 1)"
        );
        // At this point |map| should be deprecated and disconnected from the
        // transition tree.
        check!(Map::is_deprecated(map.arrow().arrow().arrow()), c"map->is_deprecated()");
        check!(!Map::is_deprecated(split_map.arrow().arrow().arrow()), c"!split_map->is_deprecated()");
        check!(Map::is_stable(map2.arrow().arrow().arrow()), c"map2->is_stable()");
        check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
        // Fill in transition tree of |map2| so that it can't have more transitions.
        for i in 0..TransitionsAccessor::MAX_NUMBER_OF_TRANSITIONS {
            check!(
                TransitionsAccessor::can_have_more_transitions(isolate, map2),
                c"TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
            );
            let name = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::make_name(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"foo".as_ptr(), i);
            Map::copy_with_field(
                isolate,
                map2,
                DirectHandle::<Name>::from_direct_handle(name),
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
        let mut checker = rt::room!(CheckNormalize);
        CheckNormalize::check(&raw mut checker, isolate, map2, updated_map, expectations);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_reconfigure_property_split_map_transitions_overflow_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReconfigurePropertySplitMapTransitionsOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2155,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            UniquePtrFieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest>::new_field_type_tracking_test_reconfigure_property_split_map_transitions_overflow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_RECONFIGURE_PROPERTY_SPLIT_MAP_TRANSITIONS_OVERFLOW_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
        //
        // A set of tests checking split map deprecation.
        //
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTestVtable {
        destroy: FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestReconfigurePropertySplitMapTransitionsOverflowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
///
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateDirectionCheck {
    Fwd,
    Bwd,
}

pub unsafe fn test_generalize_field_with_special_transition<TestConfig: Copy>(
    isolate: *mut Isolate,
    config: *mut TestConfig,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) where
    TestConfig: Transition,
{
    rt::local!(expectations_a = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::create(isolate, 0);
    for _ in 0..PROP_COUNT {
        map_a = Expectations::add_data_field(
            expectations_a,
            DirectHandle::<Map>::from_handle(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    check!(!Map::is_deprecated(map_a.arrow().arrow()), c"!map_a->is_deprecated()");
    check!(Map::is_stable(map_a.arrow().arrow()), c"map_a->is_stable()");
    check!(Expectations::check(expectations_a, map_a.deref()), c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    check!(Map::owns_descriptors(map_a.arrow().arrow()), c"map_a->owns_descriptors()");
    let mut map_b = <TestConfig as Transition>::transition(
        config,
        DirectHandle::<Map>::from_handle(map_a),
        &raw mut expectations_b,
    );
    // |map| should still match expectations.
    check!(!Map::is_deprecated(map_a.arrow().arrow()), c"!map_a->is_deprecated()");
    check!(Expectations::check(expectations_a, map_a.deref()), c"expectations_a.Check(*map_a)");
    check!(!Map::is_deprecated(map_b.arrow().arrow()), c"!map_b->is_deprecated()");
    check!(Map::is_stable(map_b.arrow().arrow()), c"map_b->is_stable()");
    check!(Expectations::check(&raw const expectations_b, map_b.deref()), c"expectations_b.Check(*map_b)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = create_dummy_optimized_code(isolate);
    let code_field_repr = create_dummy_optimized_code(isolate);
    let code_field_const = create_dummy_optimized_code(isolate);
    let field_owner = Handle::<Map>::with_object(
        Map::find_field_owner(
            (*if matches!(direction, UpdateDirectionCheck::Fwd) { &raw mut map_b } else { &raw mut map_a })
                .arrow()
                .arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::install_dependency(
        isolate,
        code_field_type,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_TYPE_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_repr,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_REPRESENTATION_GROUP),
    );
    DependentCode::install_dependency(
        isolate,
        code_field_const,
        Handle::<UnionPropertyCell>::from_handle::<Map>(field_owner),
        FlagsFooEnum::from_flag(DependentCode::FIELD_CONST_GROUP),
    );
    check!(
        !Code::marked_for_deoptimization(code_field_type.arrow().arrow()),
        c"!code_field_type->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_repr.arrow().arrow()),
        c"!code_field_repr->marked_for_deoptimization()"
    );
    check!(
        !Code::marked_for_deoptimization(code_field_const.arrow().arrow()),
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; PROP_COUNT as usize]);
    rt::construct_array(updated_maps as *mut DirectHandle<Map>, rt::len(updated_maps), |e_1| {
        *e_1 = DirectHandle::<Map>::new()
    });
    for i in 0..PROP_COUNT {
        let mut new_map_a = DirectHandle::<Map>::from_handle(map_a);
        let mut new_map_b = DirectHandle::<Map>::from_handle(map_b);
        let map_to_change = DirectHandle::<Map>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
            &raw mut map_a
        } else {
            &raw mut map_b
        });
        let changed_map = DirectHandle::<Map>::from_handle(reconfigure_property(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            PropertyKind::Data,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(updated_maps as *mut DirectHandle<Map>).offset(i as isize) = changed_map;
        Expectations::set_data_field(
            expectations_a,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        Expectations::set_data_field(
            &raw mut expectations_b,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        if matches!(direction, UpdateDirectionCheck::Fwd) {
            new_map_a = changed_map;
            check!(Expectations::check(expectations_a, new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
        } else {
            new_map_b = changed_map;
            check!(
                Expectations::check(&raw const expectations_b, new_map_b.deref()),
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.arrow().arrow().arrow()).base.base.ne(Map::prototype(
            new_map_b.arrow().arrow().arrow(),
        )
        .base
        .base)
        {
            let mut tmp = *expectations_a;
            <TestConfig as Transition>::transition(config, new_map_a, &raw mut tmp);
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
        }
        match expected_alert {
            ChangeAlertMechanism::Deprecation => {
                check!(Map::is_deprecated(map_to_change.arrow().arrow().arrow()), c"map_to_change->is_deprecated()");
                check_ne_3!(map_to_change.deref(), changed_map.deref(), c"*map_to_change != *changed_map");
                check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(updated_maps as *mut DirectHandle<Map>).offset((i - 1) as isize))
                                .arrow()
                                .arrow()
                                .arrow()
                        ),
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::update(isolate, map_to_change);
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(changed_map.deref(), changed_map2.deref());
                rt::check!(_cmp, v8_fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::update(isolate, new_map_a);
                new_map_b = Map::update(isolate, new_map_b);
                check!(!Map::is_deprecated(new_map_a.arrow().arrow().arrow()), c"!new_map_a->is_deprecated()");
                check!(!Map::is_dictionary_map(new_map_a.arrow().arrow().arrow()), c"!new_map_a->is_dictionary_map()");
                check!(!Map::is_deprecated(new_map_b.arrow().arrow().arrow()), c"!new_map_b->is_deprecated()");
                check!(!Map::is_dictionary_map(new_map_b.arrow().arrow().arrow()), c"!new_map_b->is_dictionary_map()");
                // If Map::try_update() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle::<Map>::new();
                check!(
                    Map::try_update(isolate, map_a).to_handle_direct_handle(&raw mut tmp_map),
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map_a.deref(), tmp_map.deref());
                rt::check!(_cmp, v8_fatal, c"*new_map_a == *tmp_map");
                check!(
                    Map::try_update(isolate, map_b).to_handle_direct_handle(&raw mut tmp_map),
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(new_map_b.deref(), tmp_map.deref());
                rt::check!(_cmp, v8_fatal, c"*new_map_b == *tmp_map");
                check!(Expectations::check(expectations_a, new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
                check!(
                    Expectations::check(&raw const expectations_b, new_map_b.deref()),
                    c"expectations_b.Check(*new_map_b)"
                );
                check!(
                    !is_undefined(Map::get_back_pointer(new_map_b.arrow().arrow().arrow())),
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            ChangeAlertMechanism::FieldOwnerDependency => {
                check!(!Map::is_deprecated(map_a.arrow().arrow()), c"!map_a->is_deprecated()");
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map_a.deref(), new_map_a.deref());
                rt::check!(_cmp, v8_fatal, c"*map_a == *new_map_a");
                check_ne_3!(map_a.deref(), new_map_b.deref(), c"*map_a != *new_map_b");
                check!(!Map::is_deprecated(map_b.arrow().arrow()), c"!map_b->is_deprecated()");
                let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map_b.deref(), new_map_b.deref());
                rt::check!(_cmp, v8_fatal, c"*map_b == *new_map_b");
                check_ne_3!(map_b.deref(), new_map_a.deref(), c"*map_b != *new_map_a");
                check!(
                    Expectations::check(&raw const expectations_b, new_map_b.deref()),
                    c"expectations_b.Check(*new_map_b)"
                );
                check!(Expectations::check(expectations_a, new_map_a.deref()), c"expectations_a.Check(*new_map_a)");
            }
            ChangeAlertMechanism::NoAlert => {
                unreachable!();
            }
        }
    }
    check_code_object_for_deopt(
        from,
        expected,
        DirectHandle::<Code>::from_handle(code_field_type),
        DirectHandle::<Code>::from_handle(code_field_repr),
        DirectHandle::<Code>::from_handle(code_field_const),
        matches!(expected_alert, ChangeAlertMechanism::FieldOwnerDependency),
    );
    let active_map = (*updated_maps)[6];
    let old_map = DirectHandle::<Map>::from_handle(*if matches!(direction, UpdateDirectionCheck::Fwd) {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    check!(!Map::is_deprecated(active_map.arrow().arrow().arrow()), c"!active_map->is_deprecated()");
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::update(isolate, old_map);
    let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(active_map.deref(), updated_map.deref());
    rt::check!(_cmp, v8_fatal, c"*active_map == *updated_map");
    check_migration_target(isolate, map_a.deref(), updated_map.deref());
    for i in 0..PROP_COUNT {
        updated_map = Map::update(isolate, *(updated_maps as *mut DirectHandle<Map>).offset(i as isize));
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(active_map.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*active_map == *updated_map");
        check_migration_target(
            isolate,
            (*(updated_maps as *mut DirectHandle<Map>).offset(i as isize)).deref(),
            updated_map.deref(),
        );
    }
}

pub unsafe fn test_multiple_elements_kind_transitions<TestConfig: Copy>(
    isolate: *mut Isolate,
    config: *mut TestConfig,
    direction: UpdateDirectionCheck,
) where
    TestConfig: Transition,
{
    let value_type = FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
    let any_type = FieldType::any_with_isolate(isolate);
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        direction,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        direction,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::double(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        ChangeAlertMechanism::Deprecation,
        direction,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig; 3] = [
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                FROZEN,
                FactoryBase::<Factory>::frozen_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                SEALED,
                FactoryBase::<Factory>::sealed_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                NONE,
                FactoryBase::<Factory>::nonextensible_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        {
            let mut t = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t as *mut UpdateDirectionCheck) = UpdateDirectionCheck::Fwd;
            *(&raw mut t as *mut UpdateDirectionCheck).add(1) = UpdateDirectionCheck::Bwd;
            let range = initializer_list::<UpdateDirectionCheck> {
                __begin: &raw mut t as *const UpdateDirectionCheck,
                __size: 2,
            };
            for direction in rt::each(range.begin(), range.end()) {
                let mut i: usize = 0;
                while i < arraysize!(configs) {
                    test_multiple_elements_kind_transitions::<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig>(isolate, (&raw mut configs as *mut FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig).add(i), *direction);
                    i += 1;
                }
            }
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_elements_kind_transition_from_map_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ElementsKindTransitionFromMapOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2433,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest>::new_field_type_tracking_test_elements_kind_transition_from_map_owning_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    pub isolate: *mut Isolate,
    pub attributes: PropertyAttributes,
    pub symbol: Handle<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        attributes: PropertyAttributes,
        symbol: Handle<Symbol>,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        Expectations::set_elements_kind(expectations, (*this).elements_kind);
        Expectations::change_attributes_for_all_properties(expectations, (*this).attributes);
        Map::copy_for_prevent_extensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle::<Symbol>::from_handle((*this).symbol),
            c"CopyForPreventExtensions".as_ptr(),
            false,
        )
    }
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestVtable {
        destroy: FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Transition: Sized {
    unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map>;
}

impl Transition for FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline(always)]
    unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        FieldTypeTrackingTestElementsKindTransitionFromMapOwningDescriptorTestTestBodyTestConfig::transition(
            this,
            map,
            expectations,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig;
            3] = [
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                FROZEN,
                FactoryBase::<Factory>::frozen_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                SEALED,
                FactoryBase::<Factory>::sealed_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(
                isolate,
                NONE,
                FactoryBase::<Factory>::nonextensible_symbol::<Isolate>(factory as *mut FactoryBase<Factory>),
                ElementsKind::HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        {
            let mut t = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t as *mut UpdateDirectionCheck) = UpdateDirectionCheck::Fwd;
            *(&raw mut t as *mut UpdateDirectionCheck).add(1) = UpdateDirectionCheck::Bwd;
            let range = initializer_list::<UpdateDirectionCheck> {
                __begin: &raw mut t as *const UpdateDirectionCheck,
                __size: 2,
            };
            for direction in rt::each(range.begin(), range.end()) {
                let mut i: usize = 0;
                while i < arraysize!(configs) {
                    test_multiple_elements_kind_transitions::<FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig>(isolate, (&raw mut configs as *mut FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig).add(i), *direction);
                    i += 1;
                }
            }
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_elements_kind_transition_from_map_not_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ElementsKindTransitionFromMapNotOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2472,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            UniquePtrFieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest,
                        >::new_field_type_tracking_test_elements_kind_transition_from_map_not_owning_descriptor_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    pub isolate: *mut Isolate,
    pub attributes: PropertyAttributes,
    pub symbol: Handle<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        attributes: PropertyAttributes,
        symbol: Handle<Symbol>,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        let any_type = FieldType::any_with_isolate((*this).isolate);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        check!(Map::owns_descriptors(map.arrow().arrow().arrow()), c"map->owns_descriptors()");
        Map::copy_with_field(
            (*this).isolate,
            map,
            DirectHandle::<Name>::from_handle_string(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::make_string_isolate(
                (*this).isolate, c"foo".as_ptr()
            )),
            any_type,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            TransitionFlag::INSERT_TRANSITION,
        )
        .to_handle_checked();
        check!(!Map::owns_descriptors(map.arrow().arrow().arrow()), c"!map->owns_descriptors()");
        Expectations::set_elements_kind(expectations, (*this).elements_kind);
        Expectations::change_attributes_for_all_properties(expectations, (*this).attributes);
        Map::copy_for_prevent_extensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle::<Symbol>::from_handle((*this).symbol),
            c"CopyForPreventExtensions".as_ptr(),
            false,
        )
    }
}

impl FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_ELEMENTS_KIND_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestVtable {
        destroy: FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Transition for FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline(always)]
    unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        FieldTypeTrackingTestElementsKindTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::transition(
            this,
            map,
            expectations,
        )
    }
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

pub unsafe fn test_multiple_prototype_transitions<TestConfig: Copy>(isolate: *mut Isolate, config: *mut TestConfig)
where
    TestConfig: Transition,
{
    let value_type = FieldType::class_direct_handle(DirectHandle::<Map>::from_handle(Map::create(isolate, 0)), isolate);
    let any_type = FieldType::any_with_isolate(isolate);
    // Smi + HeapObject -> Tagged

    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    // HeapObject + HeapObject -> Tagged

    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    // Double + HeapObject -> Tagged

    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: any_type,
        },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Const,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        &CRFTData {
            constness: PropertyConstness::Mutable,
            representation: Representation::heap_object(),
            type_: value_type,
        },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::tagged(), type_: any_type },
        ChangeAlertMechanism::FieldOwnerDependency,
        UpdateDirectionCheck::Fwd,
    );
    // Smi + Double -> Double

    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::smi(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type },
        ChangeAlertMechanism::Deprecation,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Const, representation: Representation::double(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        ChangeAlertMechanism::Deprecation,
        UpdateDirectionCheck::Fwd,
    );
    test_generalize_field_with_special_transition::<TestConfig>(
        isolate,
        config,
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::smi(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        &CRFTData { constness: PropertyConstness::Mutable, representation: Representation::double(), type_: any_type },
        ChangeAlertMechanism::Deprecation,
        UpdateDirectionCheck::Fwd,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config =
            FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig::new(isolate);
        test_multiple_prototype_transitions::<
            FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig,
        >(isolate, &raw mut config);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_prototype_transition_from_map_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrototypeTransitionFromMapOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2668,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest>::new_field_type_tracking_test_prototype_transition_from_map_owning_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    pub isolate: *mut Isolate,
    pub prototype: Handle<JSObject>,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate, prototype: Handle::<JSObject>::new() };
        let factory = Isolate::factory(isolate);
        this.prototype = Factory::new_js_object_from_map(
            factory,
            DirectHandle::<Map>::from_handle(Map::create(isolate, 0)),
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        rt::local!(update = MapUpdater::construct((*this).isolate, map));
        MapUpdater::apply_prototype_transition(
            update,
            DirectHandleNullJSPrototype::from_handle_js_object((*this).prototype),
        )
    }
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_OWNING_DESCRIPTOR_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestVtable {
        destroy: FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Transition for FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig {
    #[inline(always)]
    unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        FieldTypeTrackingTestPrototypeTransitionFromMapOwningDescriptorTestTestBodyTestConfig::transition(
            this,
            map,
            expectations,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut config =
            FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::new(isolate);
        test_multiple_prototype_transitions::<
            FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig,
        >(isolate, &raw mut config);
    }
}

pub static FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_prototype_transition_from_map_not_owning_descriptor_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrototypeTransitionFromMapNotOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2689,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            UniquePtrFieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest>::new_field_type_tracking_test_prototype_transition_from_map_not_owning_descriptor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    pub isolate: *mut Isolate,
    pub prototype: Handle<JSObject>,
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate, prototype: Handle::<JSObject>::new() };
        let factory = Isolate::factory(isolate);
        this.prototype = Factory::new_js_object_from_map(
            factory,
            DirectHandle::<Map>::from_handle(Map::create(isolate, 0)),
            AllocationType::Young,
            MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
            NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        let any_type = FieldType::any_with_isolate((*this).isolate);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        if Map::owns_descriptors(map.arrow().arrow().arrow()) {
            Map::copy_with_field(
                (*this).isolate,
                map,
                DirectHandle::<Name>::from_handle_string(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::make_string_isolate(
                    (*this).isolate, c"foo".as_ptr()
                )),
                any_type,
                NONE,
                PropertyConstness::Mutable,
                Representation::smi(),
                TransitionFlag::INSERT_TRANSITION,
            )
            .to_handle_checked();
        }
        check!(!Map::owns_descriptors(map.arrow().arrow().arrow()), c"!map->owns_descriptors()");
        rt::local!(update = MapUpdater::construct((*this).isolate, map));
        MapUpdater::apply_prototype_transition(
            update,
            DirectHandleNullJSPrototype::from_handle_js_object((*this).prototype),
        )
    }
}

impl FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_PROTOTYPE_TRANSITION_FROM_MAP_NOT_OWNING_DESCRIPTOR_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestVtable {
        destroy: FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Transition for FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig {
    #[inline(always)]
    unsafe fn transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        FieldTypeTrackingTestPrototypeTransitionFromMapNotOwningDescriptorTestTestBodyTestConfig::transition(
            this,
            map,
            expectations,
        )
    }
}

//
// A set of tests for higher level transitioning mechanics.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataFieldOperator {
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub attributes: PropertyAttributes,
    pub heap_type: DirectHandle<FieldType>,
    pub value: DirectHandle<Object>,
}

impl TransitionToDataFieldOperator {
    #[inline]
    pub unsafe fn new(
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        value: DirectHandle<Object>,
        attributes: PropertyAttributes,
    ) -> Self {
        Self { constness, representation, attributes, heap_type, value }
    }

    #[inline]
    pub unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::transition_to_data_field(
            expectations,
            map,
            (*this).attributes,
            (*this).constness,
            (*this).representation,
            (*this).heap_type,
            (*this).value,
        )
    }
}

pub trait DoTransition: Sized {
    unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map>;
}

impl DoTransition for TransitionToDataFieldOperator {
    #[inline(always)]
    unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        TransitionToDataFieldOperator::do_transition(this, expectations, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataConstantOperator {
    pub attributes: PropertyAttributes,
    pub value: Handle<JSFunction>,
}

impl TransitionToDataConstantOperator {
    #[inline]
    pub unsafe fn new(value: Handle<JSFunction>, attributes: PropertyAttributes) -> Self { Self { attributes, value } }

    #[inline]
    pub unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::transition_to_data_constant(
            expectations,
            map,
            (*this).attributes,
            DirectHandle::<JSFunction>::from_handle((*this).value),
        )
    }
}

impl DoTransition for TransitionToDataConstantOperator {
    #[inline(always)]
    unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        TransitionToDataConstantOperator::do_transition(this, expectations, map)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToAccessorConstantOperator {
    pub attributes: PropertyAttributes,
    pub pair: Handle<AccessorPair>,
}

impl TransitionToAccessorConstantOperator {
    #[inline]
    pub unsafe fn new(pair: Handle<AccessorPair>, attributes: PropertyAttributes) -> Self { Self { attributes, pair } }

    #[inline]
    pub unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::transition_to_accessor_constant(
            expectations,
            map,
            (*this).attributes,
            DirectHandle::<AccessorPair>::from_handle((*this).pair),
        )
    }
}

impl DoTransition for TransitionToAccessorConstantOperator {
    #[inline(always)]
    unsafe fn do_transition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        TransitionToAccessorConstantOperator::do_transition(this, expectations, map)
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
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
        check!(Map::is_deprecated(map1.arrow().arrow().arrow()), c"map1->is_deprecated()");
        check_ne_3!(map1.deref(), map2.deref(), c"*map1 != *map2");
        let updated_map = Map::update(isolate, map1);
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map2.deref(), updated_map.deref());
        rt::check!(_cmp, v8_fatal, c"*map2 == *updated_map");
        check_migration_target(isolate, map1.deref(), updated_map.deref());
        Expectations::set_data_field_property_attributes(
            expectations,
            (*this).descriptor,
            (*this).attributes,
            (*this).constness,
            (*this).representation,
            (*this).heap_type,
        );
        check!(Expectations::check(expectations, map2.deref()), c"expectations->Check(*map2)");
    }
}

pub trait Check_2: Sized {
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    );
}

impl Check_2 for FieldGeneralizationChecker {
    #[inline(always)]
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        FieldGeneralizationChecker::check(this, isolate, expectations, map1, map2)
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
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        check!(!Map::is_deprecated(map2.arrow().arrow().arrow()), c"!map2->is_deprecated()");
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(map1.deref(), map2.deref());
        rt::check!(_cmp, v8_fatal, c"*map1 == *map2");
        check!(Expectations::check(expectations, map2.deref()), c"expectations->Check(*map2)");
    }
}

impl Check_2 for SameMapChecker {
    #[inline(always)]
    unsafe fn check(
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        SameMapChecker::check(this, isolate, expectations, map1, map2)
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
///
pub unsafe fn test_transition_to<TransitionOp1: Copy, TransitionOp2: Copy, Checker: Copy>(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionOp1,
    transition_op2: *mut TransitionOp2,
    checker: *mut Checker,
) where
    TransitionOp1: DoTransition,
    TransitionOp2: DoTransition,
    Checker: Check_2,
{
    let any_type = FieldType::any_with_isolate(isolate);
    rt::local!(expectations = Expectations::construct(isolate));
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..PROP_COUNT - 1 {
        map = DirectHandle::<Map>::from_handle(Expectations::add_data_field(
            expectations,
            map,
            NONE,
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
        ));
    }
    check!(Expectations::check(expectations, map.deref()), c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = <TransitionOp1 as DoTransition>::do_transition(transition_op1, &raw mut expectations1, map);
    check!(Expectations::check(&raw const expectations1, map1.deref()), c"expectations1.Check(*map1)");
    let mut expectations2 = *expectations;
    let map2 = <TransitionOp2 as DoTransition>::do_transition(transition_op2, &raw mut expectations2, map);
    // Let the test customization do the check.
    <Checker as Check_2>::check(checker, isolate, &raw mut expectations2, map1, map2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let any_type = FieldType::any_with_isolate(isolate);
        let value1 =
            DirectHandle::<Object>::with_object_object(TaggedObject::from_tagged_impl(Smi::zero().base), isolate);
        let mut transition_op1 = TransitionToDataFieldOperator::new(
            PropertyConstness::Mutable,
            Representation::smi(),
            any_type,
            value1,
            NONE,
        );
        let value2 = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            0.0,
        ));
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
        test_transition_to::<TransitionToDataFieldOperator, TransitionToDataFieldOperator, FieldGeneralizationChecker>(
            isolate,
            &raw mut transition_op1,
            &raw mut transition_op2,
            &raw mut checker,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_field_to_data_field_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestTransitionDataFieldToDataFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionDataFieldToDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2920,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            UniquePtrFieldTypeTrackingTestTransitionDataFieldToDataFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestTransitionDataFieldToDataFieldTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestTransitionDataFieldToDataFieldTest>::new_field_type_tracking_test_transition_data_field_to_data_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestTransitionDataFieldToDataFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_FIELD_TO_DATA_FIELD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataFieldToDataFieldTestVtable {
        destroy: FieldTypeTrackingTestTransitionDataFieldToDataFieldTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestTransitionDataFieldToDataFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestTransitionDataFieldToDataFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let js_func = Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        let mut transition_op = TransitionToDataConstantOperator::new(js_func, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to::<TransitionToDataConstantOperator, TransitionToDataConstantOperator, SameMapChecker>(
            isolate,
            &raw mut transition_op,
            &raw mut transition_op,
            &raw mut checker,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_same_data_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionDataConstantToSameDataConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2939,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            UniquePtrFieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest>::new_field_type_tracking_test_transition_data_constant_to_same_data_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_SAME_DATA_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTestVtable {
        destroy: FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestTransitionDataConstantToSameDataConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let name = DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
            factory as *mut FactoryBase<Factory>,
        ));
        let sloppy_map = DirectHandle::<Map>::from_handle(Map::copy_initial_map(
            isolate,
            DirectHandle::<Map>::from_handle(Isolate::function_map(isolate)),
        ));
        let info = DirectHandle::<SharedFunctionInfo>::from_handle(Factory::new_shared_function_info_for_builtin(
            factory,
            MaybeDirectHandle::<String>::from_direct_handle(name),
            builtin::Illegal,
            0,
            DONT_ADAPT,
            FunctionKind::NormalFunction,
        ));
        check!(Map::is_stable(sloppy_map.arrow().arrow().arrow()), c"sloppy_map->is_stable()");
        let js_func1: Handle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, sloppy_map))
        };
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let js_func2: Handle<JSFunction> = {
            rt::local!(
                t = JSFunctionBuilder::construct(
                    isolate,
                    info,
                    DirectHandle::<Context>::from_handle_native_context(Isolate::native_context(isolate))
                )
            );
            JSFunctionBuilder::build(JSFunctionBuilder::set_map(t, sloppy_map))
        };
        let mut transition_op2 = TransitionToDataConstantOperator::new(js_func2, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to::<TransitionToDataConstantOperator, TransitionToDataConstantOperator, SameMapChecker>(
            isolate,
            &raw mut transition_op1,
            &raw mut transition_op2,
            &raw mut checker,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_another_data_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionDataConstantToAnotherDataConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2951,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            UniquePtrFieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest>::new_field_type_tracking_test_transition_data_constant_to_another_data_constant_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_ANOTHER_DATA_CONSTANT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTestVtable {
        destroy: FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestTransitionDataConstantToAnotherDataConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let factory = Isolate::factory(isolate);
        let any_type = FieldType::any_with_isolate(isolate);
        let js_func1 = Factory::new_function_for_testing(
            factory,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::empty_string(
                factory as *mut FactoryBase<Factory>,
            )),
        );
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let value2 = DirectHandle::<Object>::from_handle_heap_number(FactoryBase::<Factory>::new_heap_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            0.0,
        ));
        let mut transition_op2 = TransitionToDataFieldOperator::new(
            PropertyConstness::Mutable,
            Representation::tagged(),
            any_type,
            value2,
            NONE,
        );
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to::<TransitionToDataConstantOperator, TransitionToDataFieldOperator, SameMapChecker>(
            isolate,
            &raw mut transition_op1,
            &raw mut transition_op2,
            &raw mut checker,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_data_constant_to_data_field_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestTransitionDataConstantToDataFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionDataConstantToDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2979,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            UniquePtrFieldTypeTrackingTestTransitionDataConstantToDataFieldTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FieldTypeTrackingTestTransitionDataConstantToDataFieldTest>,
                >(TestFactoryImplVtable::<
                    FieldTypeTrackingTestTransitionDataConstantToDataFieldTest,
                >::new_field_type_tracking_test_transition_data_constant_to_data_field_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestTransitionDataConstantToDataFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_TRANSITION_DATA_CONSTANT_TO_DATA_FIELD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestTransitionDataConstantToDataFieldTestVtable {
        destroy: FieldTypeTrackingTestTransitionDataConstantToDataFieldTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestTransitionDataConstantToDataFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestTransitionDataConstantToDataFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let pair = create_accessor_pair(isolate, true, true);
        let mut transition_op = TransitionToAccessorConstantOperator::new(pair, NONE);
        let mut checker = rt::room!(SameMapChecker);
        test_transition_to::<TransitionToAccessorConstantOperator, TransitionToAccessorConstantOperator, SameMapChecker>(
            isolate,
            &raw mut transition_op,
            &raw mut transition_op,
            &raw mut checker,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_transition_accessor_constant_to_same_accessor_constant_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionAccessorConstantToSameAccessorConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2998,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            UniquePtrFieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest::release({
                *t_4.p() =
                    make_unique::<
                        TestFactoryImplVtable<
                            FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest,
                        >,
                    >(
                        TestFactoryImplVtable::<
                            FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest,
                        >::new_field_type_tracking_test_transition_accessor_constant_to_same_accessor_constant_test(
                        ),
                    );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_TRANSITION_ACCESSOR_CONSTANT_TO_SAME_ACCESSOR_CONSTANT_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTestVtable {
        destroy: FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestTransitionAccessorConstantToSameAccessorConstantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
// TEST(TransitionAccessorConstantToAnotherAccessorConstant)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestHoleyHeapNumberTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestHoleyHeapNumberTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let mut mhn = FactoryBase::<Factory>::new_heap_number_from_bits::<{ AllocationType::Young as u8 }, Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            HOLE_NAN_INT64,
        );
        let _cmp = cmp_eq_impl_usize_2(HOLE_NAN_INT64, HeapNumber::value_as_bits(mhn.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        mhn =
            FactoryBase::<Factory>::new_heap_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0);
        check_eq_3!(0, HeapNumber::value_as_bits(mhn.arrow().arrow()), c"uint64_t{0} == mhn->value_as_bits()");
        HeapNumber::set_value_as_bits(mhn.arrow().arrow(), HOLE_NAN_INT64);
        let _cmp = cmp_eq_impl_usize_2(HOLE_NAN_INT64, HeapNumber::value_as_bits(mhn.arrow().arrow()));
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        // Ensure that new storage for uninitialized value or mutable heap number
        // with uninitialized sentinel (HOLE_NAN_INT64) is a mutable heap number
        // with uninitialized sentinel.
        let mut obj =
            DirectHandle::<Object>::from_handle_smi_union_3(Object::new_storage_for(
                isolate,
                Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<UninitializedHole>(
                    FactoryBase::<Factory>::uninitialized_value(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                ),
                Representation::double(),
            ));
        check!(is_uninitialized_heap_number(obj.deref_object()), c"IsUninitializedHeapNumber(*obj)");
        obj = DirectHandle::<Object>::from_handle_smi_union_3(Object::new_storage_for(
            isolate,
            Handle::<UnionHeapNumberHoleUninitializedHeapNumber>::from_handle::<HeapNumber>(mhn),
            Representation::double(),
        ));
        check!(is_heap_number(obj.deref_object()), c"IsHeapNumber(*obj)");
        let _cmp = cmp_eq_impl_usize_2(
            HOLE_NAN_INT64,
            HeapNumber::value_as_bits(
                cast::<TaggedObject, Tagged<HeapNumber>, HeapNumber, Object>(obj.deref_object()).arrow(),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"kHoleNanInt64 == Cast<HeapNumber>(*obj)->value_as_bits()");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_holey_heap_number_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestHoleyHeapNumberTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"HoleyHeapNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3011,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            UniquePtrFieldTypeTrackingTestHoleyHeapNumberTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestHoleyHeapNumberTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestHoleyHeapNumberTest>::new_field_type_tracking_test_holey_heap_number_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestHoleyHeapNumberTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_HOLEY_HEAP_NUMBER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
        // TEST(TransitionAccessorConstantToAnotherAccessorConstant)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestHoleyHeapNumberTestVtable {
        destroy: FieldTypeTrackingTestHoleyHeapNumberTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestHoleyHeapNumberTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestHoleyHeapNumberTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            allow_natives_syntax = FlagScope::<bool>::construct(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true)
        );
        let store_func_source: *const i8 = c"function store(o, v) {  %SetNamedProperty(o, 'v', v);}".as_ptr();
        FieldTypeTrackingTest::test_store_to_constant_field_plus_minus_zero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::test_store_to_constant_field_nan(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_plus_minus_zero_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreToConstantField_PlusMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3036,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            UniquePtrFieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest>,
                >(TestFactoryImplVtable::<
                    FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest,
                >::new_field_type_tracking_test_store_to_constant_field_plus_minus_zero_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_PLUS_MINUS_ZERO_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTestVtable {
        destroy: FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestStoreToConstantFieldPlusMinusZeroTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  Object.defineProperty(o, 'v',                         {value: v,                          writable: true,                          configurable: true,                          enumerable: true});}".as_ptr();
        FieldTypeTrackingTest::test_store_to_constant_field_plus_minus_zero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::test_store_to_constant_field_nan(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_object_define_property_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreToConstantField_ObjectDefineProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3049,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            UniquePtrFieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest>::new_field_type_tracking_test_store_to_constant_field_object_define_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_OBJECT_DEFINE_PROPERTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTestVtable {
        destroy: FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestStoreToConstantFieldObjectDefinePropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  Reflect.set(o, 'v', v);}".as_ptr();
        FieldTypeTrackingTest::test_store_to_constant_field_plus_minus_zero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::test_store_to_constant_field_nan(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_reflect_set_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestStoreToConstantFieldReflectSetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreToConstantField_ReflectSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3064,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            UniquePtrFieldTypeTrackingTestStoreToConstantFieldReflectSetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestStoreToConstantFieldReflectSetTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestStoreToConstantFieldReflectSetTest>::new_field_type_tracking_test_store_to_constant_field_reflect_set_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldReflectSetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_REFLECT_SET_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldReflectSetTestVtable {
        destroy: FieldTypeTrackingTestStoreToConstantFieldReflectSetTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestStoreToConstantFieldReflectSetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestStoreToConstantFieldReflectSetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    pub unsafe fn test_body(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  o.v = v;}".as_ptr();
        FieldTypeTrackingTest::test_store_to_constant_field_plus_minus_zero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::test_store_to_constant_field_nan(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_store_to_constant_field_store_ic_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestStoreToConstantFieldStoreICTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StoreToConstantField_StoreIC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3075,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            UniquePtrFieldTypeTrackingTestStoreToConstantFieldStoreICTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestStoreToConstantFieldStoreICTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestStoreToConstantFieldStoreICTest>::new_field_type_tracking_test_store_to_constant_field_store_ic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestStoreToConstantFieldStoreICTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_STORE_TO_CONSTANT_FIELD_STORE_IC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestStoreToConstantFieldStoreICTestVtable {
        destroy: FieldTypeTrackingTestStoreToConstantFieldStoreICTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestStoreToConstantFieldStoreICTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestStoreToConstantFieldStoreICTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        check!(
            is_normalized_map_cache(Context::normalized_map_cache(
                Isolate::native_context(isolate).arrow().arrow() as *const Context
            )),
            c"IsNormalizedMapCache(isolate->native_context()->normalized_map_cache())"
        );
        let base_map = DirectHandle::<Map>::from_handle(Map::create(isolate, 4));
        let existing_normalized_map = DirectHandle::<Map>::from_handle(Map::normalize(
            isolate,
            base_map,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_ExistingMap".as_ptr(),
        ));
        Map::set_is_migration_target(existing_normalized_map.arrow().arrow().arrow(), true);
        // Normalizing a second map should hit the normalized map cache, including it
        // being OK for the new map to be a migration target.
        check!(!Map::is_migration_target(base_map.arrow().arrow().arrow()), c"!base_map->is_migration_target()");
        let new_normalized_map = DirectHandle::<Map>::from_handle(Map::normalize(
            isolate,
            base_map,
            PropertyNormalizationMode::CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_NewMap".as_ptr(),
        ));
        let _cmp = cmp_eq_impl_tagged_tagged::<Map, Map>(existing_normalized_map.deref(), new_normalized_map.deref());
        rt::check!(_cmp, v8_fatal, c"*existing_normalized_map == *new_normalized_map");
        check!(
            Map::is_migration_target(new_normalized_map.arrow().arrow().arrow()),
            c"new_normalized_map->is_migration_target()"
        );
    }
}

pub static FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_normalize_to_migration_target_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestNormalizeToMigrationTargetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NormalizeToMigrationTarget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3086,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            UniquePtrFieldTypeTrackingTestNormalizeToMigrationTargetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FieldTypeTrackingTestNormalizeToMigrationTargetTest>>(TestFactoryImplVtable::<FieldTypeTrackingTestNormalizeToMigrationTargetTest>::new_field_type_tracking_test_normalize_to_migration_target_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestNormalizeToMigrationTargetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_NORMALIZE_TO_MIGRATION_TARGET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestNormalizeToMigrationTargetTestVtable {
        destroy: FieldTypeTrackingTestNormalizeToMigrationTargetTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestNormalizeToMigrationTargetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestNormalizeToMigrationTargetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest {
    pub unsafe fn test_body(this: *mut Self) {
        const { assert!(RepresentationKind::NumRepresentations as i32 == 6) };
        for from in rt::values_in(TEST_BODY_REPS.p()) {
            let most_generic_rep = from.most_generic_in_place_change();
            check!(from.can_be_in_place_changed_to(most_generic_rep), c"from.CanBeInPlaceChangedTo(most_generic_rep)");
            let mut might_be_deprecated = false;
            for to in rt::values_in(TEST_BODY_REPS.p()) {
                // Skip representation narrowing cases.
                if !Representation::fits_into(&raw const from, to) {
                    continue;
                }
                if !from.can_be_in_place_changed_to(to) {
                    might_be_deprecated = true;
                }
            }
            check_eq_4!(
                from.might_cause_map_deprecation(),
                might_be_deprecated,
                c"from.MightCauseMapDeprecation() == might_be_deprecated"
            );
        }
    }
}

pub static FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_representation_predicates_are_in_sync_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestRepresentationPredicatesAreInSyncTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RepresentationPredicatesAreInSync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3109,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            UniquePtrFieldTypeTrackingTestRepresentationPredicatesAreInSyncTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest>,
                >(TestFactoryImplVtable::<
                    FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest,
                >::new_field_type_tracking_test_representation_predicates_are_in_sync_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_REPRESENTATION_PREDICATES_ARE_IN_SYNC_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestRepresentationPredicatesAreInSyncTestVtable {
        destroy: FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestRepresentationPredicatesAreInSyncTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    pub base: FieldTypeTrackingTest,
}

impl FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let smi_value = DirectHandle::<Smi>::from_handle(Factory::last_script_id(factory));
        let double_value = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::nan_value(
            factory as *mut FactoryBase<Factory>,
        ));
        let heapobject_value = DirectHandle::<OrderedHashMap>::from_handle(
            FactoryBase::<Factory>::empty_ordered_hash_map::<Isolate>(factory as *mut FactoryBase<Factory>),
        );
        let rep_smi = Representation::smi();
        let rep_double = Representation::double();
        let rep_heapobject = Representation::heap_object();
        let rep_tagged = Representation::tagged();
        // Verify the behavior of Object::fits_representation() with and
        // without coercion. A Smi can be "coerced" into a Double
        // representation by converting it to a HeapNumber. If coercion is
        // disallowed, that query should fail.
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_smi, true),
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_smi, false),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == Object::FitsRepresentation(*smi_value, rep_smi, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_smi, true),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_double, true),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_double, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_double, false),
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_double, false) == false");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
                rep_heapobject,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == Object::FitsRepresentation(*smi_value, rep_heapobject, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(smi_value.deref_smi().base),
                rep_heapobject,
                true,
            ),
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == false");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_tagged, true),
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_tagged, false),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == Object::FitsRepresentation(*smi_value, rep_tagged, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(smi_value.deref_smi().base), rep_tagged, true),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(double_value.deref().base.base), rep_smi, true),
            Object::fits_representation(TaggedObject::from_tagged_impl(double_value.deref().base.base), rep_smi, false),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == Object::FitsRepresentation(*double_value, rep_smi, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(TaggedObject::from_tagged_impl(double_value.deref().base.base), rep_smi, true),
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == false");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_double,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == Object::FitsRepresentation(*double_value, rep_double, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_double,
                true,
            ),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_heapobject,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == Object::FitsRepresentation(*double_value, rep_heapobject, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_tagged,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == Object::FitsRepresentation(*double_value, rep_tagged, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(double_value.deref().base.base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_smi,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == Object::FitsRepresentation(*heapobject_value, rep_smi, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_smi,
                true,
            ),
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == false");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_double,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == Object::FitsRepresentation(*heapobject_value, rep_double, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_double,
                true,
            ),
            false,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == false");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_heapobject,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == Object::FitsRepresentation(*heapobject_value, rep_heapobject, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == true");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_tagged,
                true,
            ),
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == Object::FitsRepresentation(*heapobject_value, rep_tagged, false)");
        let _cmp = cmp_eq_impl_bool(
            Object::fits_representation(
                TaggedObject::from_tagged_impl(heapobject_value.deref().base.base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, v8_fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == true");
    }
}

pub static FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_field_type_tracking_test_check_fits_representation_predicate_test_test_info() {
    *FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFieldTypeTrackingTestCheckFitsRepresentationPredicateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckFitsRepresentationPredicate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3139,
                );
                t_2.live()
            },
            get_type_id_field_type_tracking_test(),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            UniquePtrFieldTypeTrackingTestCheckFitsRepresentationPredicateTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<FieldTypeTrackingTestCheckFitsRepresentationPredicateTest>,
                >(TestFactoryImplVtable::<
                    FieldTypeTrackingTestCheckFitsRepresentationPredicateTest,
                >::new_field_type_tracking_test_check_fits_representation_predicate_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTestCheckFitsRepresentationPredicateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        FieldTypeTrackingTest::construct(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FIELD_TYPE_TRACKING_TEST_CHECK_FITS_REPRESENTATION_PREDICATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FieldTypeTrackingTest::destroy(this as *mut FieldTypeTrackingTest); }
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
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTestCheckFitsRepresentationPredicateTestVtable {
        destroy: FieldTypeTrackingTestCheckFitsRepresentationPredicateTest::destroy,
        delete: |p0| unsafe {
            FieldTypeTrackingTestCheckFitsRepresentationPredicateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: FieldTypeTrackingTestCheckFitsRepresentationPredicateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
