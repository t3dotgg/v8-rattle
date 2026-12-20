// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/field-type-tracking-unittest.cc

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0820_b0820, __Cr_unique_ptr_5317_15317, __Cr_unique_ptr_53c6_a53c6, __Cr_unique_ptr_5561_25561,
    __Cr_unique_ptr_7972_ac5accce738d7972, __Cr_unique_ptr_8fa4_28fa4, __Cr_unique_ptr_c341_7c341, make_unique_T_712,
    unique_ptr_0e7a, unique_ptr_19d1, unique_ptr_2895, unique_ptr_2b2e, unique_ptr_2e00, unique_ptr_3224,
    unique_ptr_32f4, unique_ptr_4bf5, unique_ptr_5186, unique_ptr_539c, unique_ptr_5639, unique_ptr_5f05,
    unique_ptr_6226, unique_ptr_638d, unique_ptr_63e9, unique_ptr_647e, unique_ptr_6998, unique_ptr_6d6e,
    unique_ptr_7066, unique_ptr_70bc, unique_ptr_7cb6, unique_ptr_80b0, unique_ptr_8b52, unique_ptr_9f71,
    unique_ptr_a441, unique_ptr_a5c7, unique_ptr_a8e8, unique_ptr_ac81, unique_ptr_b026, unique_ptr_b328,
    unique_ptr_bf09, unique_ptr_cf07, unique_ptr_dcac, unique_ptr_e6f7, unique_ptr_ea6b, unique_ptr_eae8,
    unique_ptr_f70a, unique_ptr_fad8, unique_ptr_fb61,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::array_DirectHandle_Map_7;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::span_DirectHandle_Map;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_6562b,
    base_CmpEQImpl_T_T_424_a50cb, base_CmpEQImpl_T_T_424_f628d, base_CmpNEImpl_T_T_425_42c5b,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::vector::base_VectorOf_T_256_260ef;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::{
    allocation_type, concurrency_mode, kDontAdapt, kHoleNanInt64, new_js_object_type, store_origin,
};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{DirectHandle, DirectHandle_JSPrototype, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, kNullMaybeHandle};
use crate::src::heap::factory::{Factory, Factory_CodeBuilder, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::casting::{
    Cast_FieldType_Object_Tagged, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::deoptimization_data::DeoptimizationData;
use crate::src::objects::dependent_code::DependentCode;
use crate::src::objects::descriptor_array::DescriptorArray;
use crate::src::objects::elements_kind::{
    ElementsKind, HOLEY_FROZEN_ELEMENTS, HOLEY_NONEXTENSIBLE_ELEMENTS, HOLEY_SEALED_ELEMENTS,
    IsTransitionableFastElementsKind, PACKED_ELEMENTS, PACKED_SMI_ELEMENTS,
};
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::function_kind::function_kind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsAccessorPair, IsHeapNumber, IsJSObject, IsUninitializedHeapNumber};
use crate::src::objects::hole::UninitializedHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSGlobalObject, JSObject};
use crate::src::objects::map::{IsNormalizedMapCache, Map};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::name::{Name, Symbol};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    Brief, CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, Object, UPDATE_WRITE_BARRIER, op_shl,
};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject, IsUninitializedHole};
use crate::src::objects::ordered_hash_table::OrderedHashMap;
use crate::src::objects::property::{Descriptor, op_shl_PropertyAttributes_ref};
use crate::src::objects::property_details::{
    FROZEN, IsGeneralizableTo_PropertyConstness, NONE, PropertyAttributes, PropertyConstness, PropertyKind,
    PropertyLocation, READ_ONLY, Representation, SEALED, property_constness, property_kind, property_location,
};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::objects::union::{JSAny, Union_Map_PropertyCell_1f90, Union_Smi_HeapNumber_0f9f, internal_Union_e13b5};
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::common::flag_utils::FlagScope;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_acbd, CmpNEImpl_f64_f64};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FieldTypeTrackingTest;
use crate::test_::unittests::test_utils::{
    MakeName, TestWithNativeContext, WithDefaultPlatformMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// TODO(ishell): fix this once TransitionToPrototype stops generalizing
// all field representations (similar to crbug/448711 where elements kind
// and observed transitions caused generalization of all fields).

/// TODO(ishell): fix this once TransitionToAccessorProperty is able to always
/// keep map in fast mode.
pub const IS_ACCESSOR_FIELD_SUPPORTED: bool = false;

/// Number of properties used in the tests.
pub const kPropCount: i32 = 7;

pub type ChangeAlertMechanism = u32;
pub const kDeprecation: ChangeAlertMechanism = 0;
pub const kFieldOwnerDependency: ChangeAlertMechanism = 1;
pub const kNoAlert: ChangeAlertMechanism = 2;

//
// Helper functions.
//

pub unsafe fn CreateAccessorPair(isolate: *mut Isolate, with_getter: bool, with_setter: bool) -> Handle<AccessorPair> {
    let factory = Isolate::factory(isolate);
    let pair = FactoryBase::<Factory>::internal_NewAccessorPair_f605e(factory as *mut FactoryBase<Factory>);
    let empty_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
        FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
    );
    if with_getter {
        let func =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(factory, empty_string));
        AccessorPair::set_getter(
            pair.internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(func.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    if with_setter {
        let func =
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Factory::NewFunctionForTesting(factory, empty_string));
        AccessorPair::set_setter(
            pair.internal_op_arrow_const_e867b().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(func.internal_op_deref_const_6bcd5().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

/// Check cached migration target map after Map::Update() and Map::TryUpdate()
pub unsafe fn CheckMigrationTarget(
    isolate: *mut Isolate,
    old_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    new_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    let target = TransitionsAccessor::GetMigrationTarget(&mut TransitionsAccessor::new(isolate, old_map, false));
    if target.base.is_null() {
        return;
    }
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(new_map, target);
    rt::check!(_cmp, V8_Fatal, c"new_map == target");
    let _cmp = CmpEQImpl_acbd(
        &MapUpdater::TryUpdateNoLock(isolate, old_map, concurrency_mode::kSynchronous),
        &raw const target,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"MapUpdater::TryUpdateNoLock(isolate, old_map, ConcurrencyMode::kSynchronous) == target"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expectations {
    pub isolate_: *mut Isolate,
    pub elements_kind_: ElementsKind,
    pub kinds_: [PropertyKind; Expectations::MAX_PROPERTIES as usize],
    pub locations_: [PropertyLocation; Expectations::MAX_PROPERTIES as usize],
    pub constnesses_: [PropertyConstness; Expectations::MAX_PROPERTIES as usize],
    pub attributes_: [PropertyAttributes; Expectations::MAX_PROPERTIES as usize],
    pub representations_: [Representation; Expectations::MAX_PROPERTIES as usize],
    /// FieldType for kField, value for DATA_CONSTANT and getter for
    /// ACCESSOR_CONSTANT.
    pub values_: [DirectHandle<Object>; Expectations::MAX_PROPERTIES as usize],
    /// Setter for ACCESSOR_CONSTANT.
    pub setter_values_: [DirectHandle<Object>; Expectations::MAX_PROPERTIES as usize],
    pub number_of_properties_: i32,
}

impl Expectations {
    pub const MAX_PROPERTIES: i32 = 10;

    #[inline]
    pub unsafe fn ctor_ElementsKind(this: *mut Self, isolate: *mut Isolate, elements_kind: ElementsKind) {
        (*this).isolate_ = isolate;
        (*this).elements_kind_ = elements_kind;
        rt::construct_array(
            &raw mut (*this).representations_ as *mut Representation,
            rt::len(&raw const (*this).representations_),
            |e_1| *e_1 = Representation::new(),
        );
        rt::construct_array(
            &raw mut (*this).values_ as *mut DirectHandle<Object>,
            rt::len(&raw const (*this).values_),
            |e_2| *e_2 = DirectHandle::<Object>::new(),
        );
        rt::construct_array(
            &raw mut (*this).setter_values_ as *mut DirectHandle<Object>,
            rt::len(&raw const (*this).setter_values_),
            |e_3| *e_3 = DirectHandle::<Object>::new(),
        );
        (*this).number_of_properties_ = 0;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Self::ctor_ElementsKind(
            this,
            isolate,
            Map::elements_kind(
                JSFunction::initial_map(Isolate::object_function(isolate).internal_op_arrow_const_e867b().op_arrow())
                    .op_arrow(),
            ),
        );
    }

    #[inline]
    pub unsafe fn Init(
        this: *mut Self,
        index: i32,
        kind: PropertyKind,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        location: PropertyLocation,
        mut representation: Representation,
        mut value: DirectHandle<Object>,
    ) {
        rt::check!(index < Self::MAX_PROPERTIES, V8_Fatal, c"index < MAX_PROPERTIES");
        *(&raw mut (*this).kinds_ as *mut PropertyKind).offset(index as isize) = kind;
        *(&raw mut (*this).locations_ as *mut PropertyLocation).offset(index as isize) = location;
        if kind == property_kind::kData
            && location == property_location::kField
            && IsTransitionableFastElementsKind((*this).elements_kind_)
        {
            // Maps with transitionable elements kinds must have the most general
            // field type.
            value = DirectHandle::<Object>::new_T_669::<FieldType>(FieldType::Any_Isolate_ptr((*this).isolate_));
            representation = Representation::Tagged();
        }
        *(&raw mut (*this).constnesses_ as *mut PropertyConstness).offset(index as isize) = constness;
        *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(index as isize) = attributes;
        *(&raw mut (*this).representations_ as *mut Representation).offset(index as isize) = representation;
        *(&raw mut (*this).values_ as *mut DirectHandle<Object>).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn Print(this: *const Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Expectations: #".as_ptr()),
                (*this).number_of_properties_,
            ),
            c"\n".as_ptr(),
        );
        let mut i: i32 = 0;
        while i < (*this).number_of_properties_ {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" ".as_ptr()), i),
                c": ".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"Descriptor @ ".as_ptr());
            if *(&raw const (*this).kinds_ as *const PropertyKind).offset(i as isize) == property_kind::kData {
                FieldType::PrintTo(
                    Cast_FieldType_Object_Tagged(
                        (*(&raw const (*this).values_ as *const DirectHandle<Object>).offset(i as isize))
                            .internal_op_deref_const_1a7e3(),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    os as *mut ostream,
                );
            } else {
                // kAccessor
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"(get: ".as_ptr()),
                                &Brief::new::<1>(
                                    (*(&raw const (*this).values_ as *const DirectHandle<Object>).offset(i as isize))
                                        .internal_op_deref_const_1a7e3()
                                        .base,
                                ),
                            ),
                            c", set: ".as_ptr(),
                        ),
                        &Brief::new::<1>(
                            (*(&raw const (*this).setter_values_ as *const DirectHandle<Object>).offset(i as isize))
                                .internal_op_deref_const_1a7e3()
                                .base,
                        ),
                    ),
                    c") ".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c" (".as_ptr());
            if *(&raw const (*this).constnesses_ as *const PropertyConstness).offset(i as isize)
                == property_constness::kConst
            {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"const ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                os as *mut ostream,
                if *(&raw const (*this).kinds_ as *const PropertyKind).offset(i as isize) == property_kind::kData {
                    c"data ".as_ptr()
                } else {
                    c"accessor ".as_ptr()
                },
            );
            if *(&raw const (*this).locations_ as *const PropertyLocation).offset(i as isize)
                == property_location::kField
            {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"field".as_ptr()),
                        c": ".as_ptr(),
                    ),
                    (*(&raw const (*this).representations_ as *const Representation).offset(i as isize)).Mnemonic(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"descriptor".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_PropertyAttributes_ref(
                    op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c", attrs: ".as_ptr()),
                    (&raw const (*this).attributes_ as *const PropertyAttributes).offset(i as isize),
                ),
                c")\n".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"\n".as_ptr());
    }

    #[inline]
    pub unsafe fn SetElementsKind(this: *mut Self, elements_kind: ElementsKind) {
        (*this).elements_kind_ = elements_kind;
    }

    #[inline]
    pub unsafe fn SetDataField_PropertyAttributes(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        Self::Init(
            this,
            index,
            property_kind::kData,
            attrs,
            constness,
            property_location::kField,
            representation,
            DirectHandle::<Object>::new_T_669::<FieldType>(field_type),
        );
    }

    #[inline]
    pub unsafe fn SetDataField(
        this: *mut Self,
        index: i32,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) {
        Self::SetDataField_PropertyAttributes(
            this,
            index,
            *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(index as isize),
            constness,
            representation,
            field_type,
        );
    }

    #[inline]
    pub unsafe fn SetAccessorField_PropertyAttributes(this: *mut Self, index: i32, attrs: PropertyAttributes) {
        Self::Init(
            this,
            index,
            property_kind::kAccessor,
            attrs,
            property_constness::kConst,
            property_location::kDescriptor,
            Representation::Tagged(),
            DirectHandle::<Object>::new_T_669::<FieldType>(FieldType::Any_Isolate_ptr((*this).isolate_)),
        );
    }

    #[inline]
    pub unsafe fn SetAccessorField(this: *mut Self, index: i32) {
        Self::SetAccessorField_PropertyAttributes(
            this,
            index,
            *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(index as isize),
        );
    }

    #[inline]
    pub unsafe fn SetDataConstant(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) {
        let field_type = DirectHandle::<FieldType>::new_Tagged_FieldType(
            FieldType::Class(HeapObject::map(
                value.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject
            )),
            (*this).isolate_,
        );
        Self::Init(
            this,
            index,
            property_kind::kData,
            attrs,
            property_constness::kConst,
            property_location::kField,
            Representation::HeapObject(),
            DirectHandle::<Object>::new_T_669::<FieldType>(field_type),
        );
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_i32_PropertyAttributes_DirectHandle_Object_Dire(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
    ) {
        Self::Init(
            this,
            index,
            property_kind::kAccessor,
            attrs,
            property_constness::kConst,
            property_location::kDescriptor,
            Representation::Tagged(),
            getter,
        );
        *(&raw mut (*this).setter_values_ as *mut DirectHandle<Object>).offset(index as isize) = setter;
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) {
        let getter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_Object_Dire(this, index, attrs, getter, setter);
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_DirectHandle_Object(
        this: *mut Self,
        index: i32,
        getter: DirectHandle<Object>,
        setter: DirectHandle<Object>,
    ) {
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_Object_Dire(
            this,
            index,
            *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(index as isize),
            getter,
            setter,
        );
    }

    #[inline]
    pub unsafe fn SetAccessorConstant(this: *mut Self, index: i32, pair: DirectHandle<AccessorPair>) {
        let getter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        Self::SetAccessorConstant_DirectHandle_Object(this, index, getter, setter);
    }

    #[inline]
    pub unsafe fn Check_Tagged_DescriptorArray(
        this: *const Self,
        descriptors: internal_Tagged_c3d49<DescriptorArray, Tagged_HeapObject>,
        descriptor: InternalIndex,
    ) -> bool {
        let details = DescriptorArray::GetDetails(descriptors.op_arrow(), descriptor);
        if details.kind() != *(&raw const (*this).kinds_ as *const PropertyKind).offset(descriptor.as_int() as isize) {
            return false;
        }
        if details.location()
            != *(&raw const (*this).locations_ as *const PropertyLocation).offset(descriptor.as_int() as isize)
        {
            return false;
        }
        if details.constness()
            != *(&raw const (*this).constnesses_ as *const PropertyConstness).offset(descriptor.as_int() as isize)
        {
            return false;
        }
        let expected_attributes =
            *(&raw const (*this).attributes_ as *const PropertyAttributes).offset(descriptor.as_int() as isize);
        if details.attributes() != expected_attributes {
            return false;
        }
        let expected_representation =
            *(&raw const (*this).representations_ as *const Representation).offset(descriptor.as_int() as isize);
        if !details.representation().Equals(expected_representation) {
            return false;
        }
        let expected_value = (*(&raw const (*this).values_ as *const DirectHandle<Object>)
            .offset(descriptor.as_int() as isize))
        .internal_op_deref_const_1a7e3();
        if details.location() == property_location::kField {
            if details.kind() == property_kind::kData {
                let type_ = DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor);
                Cast_FieldType_Object_Tagged(expected_value, SourceLocation::CurrentIfDebug())
                    .base
                    .base
                    .op_eq::<1>(type_.base.base)
            } else {
                // kAccessor
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        } else {
            let _cmp = base_CmpEQImpl_T_T_424_a50cb(property_kind::kAccessor, details.kind());
            rt::check!(_cmp, V8_Fatal, c"PropertyKind::kAccessor == details.kind()");
            let value = DescriptorArray::GetStrongValue(descriptors.op_arrow(), descriptor);
            if value.base.op_eq::<1>(expected_value.base) {
                return true;
            }
            if !IsAccessorPair(value) {
                return false;
            }
            let pair = internal_Cast_Tagged_Object_SourceLocation_520_19179::<AccessorPair>(
                value,
                SourceLocation::CurrentIfDebug(),
            );
            AccessorPair::Equals(
                pair.op_arrow(),
                expected_value,
                (*(&raw const (*this).setter_values_ as *const DirectHandle<Object>)
                    .offset(descriptor.as_int() as isize))
                .internal_op_deref_const_1a7e3(),
            )
        }
    }

    #[inline]
    pub unsafe fn Check_i32(
        this: *const Self,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        expected_nof: i32,
    ) -> bool {
        let _cmp = base_CmpEQImpl_T_T_424_16181((*this).elements_kind_, Map::elements_kind(map.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"elements_kind_ == map->elements_kind()");
        rt::check!(
            (*this).number_of_properties_ <= Self::MAX_PROPERTIES,
            V8_Fatal,
            c"number_of_properties_ <= MAX_PROPERTIES"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected_nof, Map::NumberOfOwnDescriptors(map.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"expected_nof == map->NumberOfOwnDescriptors()");
        rt::check!(!Map::is_dictionary_map(map.op_arrow()), V8_Fatal, c"!map->is_dictionary_map()");
        let descriptors = Map::instance_descriptors(map.op_arrow());
        rt::check!(expected_nof <= (*this).number_of_properties_, V8_Fatal, c"expected_nof <= number_of_properties_");
        let mut range_1 = InternalIndex_Range::new(expected_nof as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            let i = InternalIndex::op_deref(&raw mut begin_1);
            if !Self::Check_Tagged_DescriptorArray(this, descriptors, i) {
                Self::Print(this);
                return false;
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn Check(this: *const Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        Self::Check_i32(this, map, (*this).number_of_properties_)
    }

    #[inline]
    pub unsafe fn CheckNormalized(this: *const Self, map: internal_Tagged_c3d49<Map, Tagged_HeapObject>) -> bool {
        rt::check!(Map::is_dictionary_map(map.op_arrow()), V8_Fatal, c"map->is_dictionary_map()");
        let _cmp = base_CmpEQImpl_T_T_424_16181((*this).elements_kind_, Map::elements_kind(map.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"elements_kind_ == map->elements_kind()");
        // TODO(leszeks): Iterate over the key/value pairs of the map and compare
        // them against the expected fields.
        true
    }

    //
    // Helper methods for initializing expectations and adding properties to
    // given |map|.
    //

    #[inline]
    pub unsafe fn AsElementsKind(this: *mut Self, mut map: Handle<Map>, elements_kind: ElementsKind) -> Handle<Map> {
        (*this).elements_kind_ = elements_kind;
        map = Map::AsElementsKind((*this).isolate_, DirectHandle::<Map>::internal_new_T_674_f08ef(map), elements_kind);
        let _cmp = base_CmpEQImpl_T_T_424_16181(
            (*this).elements_kind_,
            Map::elements_kind(map.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"elements_kind_ == map->elements_kind()");
        map
    }

    #[inline]
    pub unsafe fn ChangeAttributesForAllProperties(this: *mut Self, attributes: PropertyAttributes) {
        let mut i: i32 = 0;
        while i < (*this).number_of_properties_ {
            *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(i as isize) = attributes;
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn AddDataField(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle<FieldType>,
    ) -> Handle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, field_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::CopyWithField(
            (*this).isolate_,
            map,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            field_type,
            attributes,
            constness,
            representation,
            INSERT_TRANSITION,
        )
        .ToHandleChecked()
    }

    #[inline]
    pub unsafe fn AddDataConstant(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataConstant(this, property_index, attributes, value);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        DirectHandle::<Map>::internal_new_T_674_f08ef(
            Map::CopyWithConstant(
                (*this).isolate_,
                map,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                DirectHandle::<Object>::new_T_669::<JSFunction>(value),
                attributes,
                INSERT_TRANSITION,
            )
            .ToHandleChecked(),
        )
    }

    #[inline]
    pub unsafe fn TransitionToDataField(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
        value: DirectHandle<Object>,
    ) -> DirectHandle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, heap_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::TransitionToDataProperty(
            (*this).isolate_,
            map,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            value,
            attributes,
            constness,
            store_origin::kNamed,
        )
    }

    #[inline]
    pub unsafe fn TransitionToDataConstant(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        value: DirectHandle<JSFunction>,
    ) -> DirectHandle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataConstant(this, property_index, attributes, value);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::TransitionToDataProperty(
            (*this).isolate_,
            map,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<JSFunction>(value),
            attributes,
            property_constness::kConst,
            store_origin::kNamed,
        )
    }

    #[inline]
    pub unsafe fn FollowDataTransition(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle<FieldType>,
    ) -> DirectHandle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, heap_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let target =
            MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(TransitionsAccessor::SearchTransition_Isolate_ptr(
                (*this).isolate_,
                map,
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                    name.internal_op_deref_const_6bcd5(),
                ),
                property_kind::kData,
                attributes,
            ));
        rt::check!(!target.is_null(), V8_Fatal, c"!target.is_null()");
        target.ToHandleChecked()
    }

    #[inline]
    pub unsafe fn AddAccessorConstant(
        this: *mut Self,
        map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> Handle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
            this,
            property_index,
            attributes,
            pair,
        );
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let mut d = Descriptor::AccessorConstant(
            DirectHandle::<Name>::new_T_669::<String_>(name),
            DirectHandle::<Object>::new_T_669::<AccessorPair>(pair),
            attributes,
        );
        Map::CopyInsertDescriptor((*this).isolate_, map, &raw mut d, INSERT_TRANSITION)
    }

    #[inline]
    pub unsafe fn TransitionToAccessorConstant(
        this: *mut Self,
        mut map: DirectHandle<Map>,
        attributes: PropertyAttributes,
        pair: DirectHandle<AccessorPair>,
    ) -> DirectHandle<Map> {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
            this,
            property_index,
            attributes,
            pair,
        );
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let getter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate_,
        );
        let descriptor = DescriptorArray::SearchWithCache(
            Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            (*this).isolate_,
            internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                name.internal_op_deref_const_6bcd5(),
            ),
            map.internal_op_deref_const_6bcd5(),
        );
        map = Map::TransitionToAccessorProperty(
            (*this).isolate_,
            map,
            DirectHandle::<Name>::new_T_669::<String_>(name),
            descriptor,
            getter,
            setter,
            attributes,
        );
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        map
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest {
    pub base: TestWithNativeContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest),
    pub Setup: unsafe fn(*mut FieldTypeTrackingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_VTABLE: rt::Const<(rt::VTable<FieldTypeTrackingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FieldTypeTrackingTest_vtable {
            destroy: FieldTypeTrackingTest::dtor,
            delete: |p0| unsafe {
                FieldTypeTrackingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FieldTypeTrackingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContext::internal_ctor_9bc85(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithNativeContext::internal_dtor_fe459(this as *mut TestWithNativeContext);
    }

    #[inline]
    pub unsafe fn Call_Handle_JSObject_Handle_Object(
        this: *mut Self,
        function: DirectHandle<JSFunction>,
        args: Handle<JSObject>,
        args_3: Handle<Object>,
    ) -> MaybeDirectHandle<Object> {
        let mut arguments: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSObject>(args),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
        ];
        MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Execution::Call(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            DirectHandle::<Object>::new_T_669::<JSFunction>(function),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Undefined>(
                FactoryBase::<Factory>::internal_undefined_value_cd139(Isolate::factory(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )) as *mut FactoryBase<Factory>),
            ),
            base_VectorOf_T_256_260ef::<DirectHandle<Object>, 2>(&raw mut arguments)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        ))
    }

    #[inline]
    pub unsafe fn TestStoreToConstantField(
        this: *mut Self,
        store_func_source: *const i8,
        value1: Handle<Object>,
        value2: Handle<Object>,
        expected_rep: Representation,
        expected_constness: PropertyConstness,
        store_repetitions: i32,
    ) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            store_func_source,
        );
        let store_func = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::GetGlobal_JSFunction_Isolate_ptr(
            isolate,
            c"store".as_ptr(),
        );
        let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 4));
        // Store value1 to obj1 and check that it got property with expected
        // representation and constness.
        let obj1 = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        for _ in 0..store_repetitions {
            Self::Call_Handle_JSObject_Handle_Object(this, store_func, obj1, value1).Check();
        }
        let map = DirectHandle::<Map>::internal_new_T_Isolate_ptr_439a9(
            HeapObject::map(obj1.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_6562b(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first,
            )
            .constness(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj2 and check that it got same map and property details
        // did not change.
        let obj2 = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        Self::Call_Handle_JSObject_Handle_Object(this, store_func, obj2, value2).Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map.internal_op_deref_const_6bcd5(),
            HeapObject::map(obj2.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == obj2->map()");
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_6562b(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first,
            )
            .constness(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"PropertyConstness::kConst == map->instance_descriptors()->GetDetails(first).constness()"
        );
        // Store value2 to obj1 and check that property became mutable.
        Self::Call_Handle_JSObject_Handle_Object(this, store_func, obj1, value2).Check();
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map.internal_op_deref_const_6bcd5(),
            HeapObject::map(obj1.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == obj1->map()");
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Map::NumberOfOwnDescriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = base_CmpEQImpl_T_T_424_6562b(
            expected_constness,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
                first,
            )
            .constness(),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_constness == map->instance_descriptors()->GetDetails(first).constness()");
    }

    #[inline]
    pub unsafe fn TestStoreToConstantField_PlusMinusZero(
        this: *mut Self,
        store_func_source: *const i8,
        store_repetitions: i32,
    ) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            store_func_source,
        );
        let minus_zero = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, -0.0),
        );
        let plus_zero = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0),
        );
        // +0 and -0 are treated as not equal upon stores.
        let kExpectedFieldConstness = property_constness::kMutable;
        Self::TestStoreToConstantField(
            this,
            store_func_source,
            minus_zero,
            plus_zero,
            Representation::Double(),
            kExpectedFieldConstness,
            store_repetitions,
        );
    }

    #[inline]
    pub unsafe fn TestStoreToConstantField_NaN(this: *mut Self, store_func_source: *const i8, store_repetitions: i32) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(
            this as *mut TestWithNativeContext,
            store_func_source,
        );
        let nan_bits: usize = 0x7FF8000000000001;
        let nan_double1 = base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const nan_bits);
        let nan_double2 = base_bit_cast_T_144_2b5b3::<usize, f64>(&(nan_bits | 0x12300));
        rt::check!(isnan_f64(nan_double1), V8_Fatal, c"std::isnan(nan_double1)");
        rt::check!(isnan_f64(nan_double2), V8_Fatal, c"std::isnan(nan_double2)");
        let _cmp = CmpNEImpl_f64_f64(nan_double1, nan_double2);
        rt::check!(_cmp, V8_Fatal, c"nan_double1 != nan_double2");
        let _cmp = CmpNEImpl_usize_usize(
            base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const nan_double1),
            base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const nan_double2),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<uint64_t>(nan_double1) != base::bit_cast<uint64_t>(nan_double2)");
        let nan1 = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, nan_double1),
        );
        let nan2 = Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, nan_double2),
        );
        // NaNs with different bit patters are not treated as equal upon stores.
        Self::TestStoreToConstantField(
            this,
            store_func_source,
            nan1,
            nan2,
            Representation::Double(),
            property_constness::kMutable,
            store_repetitions,
        );
    }
}

//
// A set of tests for property reconfiguration that makes new transition tree
// branch.
//

pub unsafe fn ReconfigureProperty(
    isolate: *mut Isolate,
    map: DirectHandle<Map>,
    modify_index: InternalIndex,
    new_kind: PropertyKind,
    new_attributes: PropertyAttributes,
    new_representation: Representation,
    new_field_type: DirectHandle<FieldType>,
) -> Handle<Map> {
    rt::local!(mu, MapUpdater);
    MapUpdater::ctor(mu, isolate, map);
    MapUpdater::ReconfigureToDataField(
        mu,
        modify_index,
        new_attributes,
        property_constness::kConst,
        new_representation,
        new_field_type,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(CreateAccessorPair(isolate, true, true));
        rt::local!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        let mut map = initial_map;
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(
            expectations,
            map,
            NONE,
            pair,
        ));
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        rt::check!(
            Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*map)"
        );
        let first = InternalIndex::new(0);
        let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map,
            first,
            property_kind::kData,
            NONE,
            Representation::None_(),
            none_type,
        ));
        // |map| did not change except marked unstable.
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        rt::check!(
            !Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*map)"
        );
        // Property kind reconfiguration always makes the field mutable.
        Expectations::SetDataField_PropertyAttributes(
            expectations,
            0,
            NONE,
            property_constness::kMutable,
            Representation::None_(),
            none_type,
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Map::is_stable(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"new_map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*new_map)"
        );
        let new_map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map,
            first,
            property_kind::kData,
            NONE,
            Representation::None_(),
            none_type,
        ));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            new_map.internal_op_deref_const_6bcd5(),
            new_map2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*new_map == *new_map2");
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            isolate,
        );
        let prepared_map = Map::PrepareForDataProperty(isolate, new_map, first, property_constness::kConst, value);
        // None to Smi generalization is trivial, map does not change.
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            new_map.internal_op_deref_const_6bcd5(),
            prepared_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*new_map == *prepared_map");
        Expectations::SetDataField_PropertyAttributes(
            expectations,
            0,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        );
        rt::check!(
            Map::is_stable(prepared_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"prepared_map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, prepared_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*prepared_map)"
        );
        // Now create an object with |map|, migrate it to |prepared_map| and ensure
        // that the data property is uninitialized.
        let factory = Isolate::factory(isolate);
        let obj = DirectHandle::<JSObject>::internal_new_T_674_f08ef(Factory::NewJSObjectFromMap(
            factory,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::MigrateToMap(isolate, obj, prepared_map, 0);
        let index = FieldIndex::ForDescriptor(prepared_map.internal_op_deref_const_6bcd5(), first);
        rt::check!(
            IsUninitializedHole(
                JSObject::RawFastPropertyAt(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index).base
            ),
            V8_Fatal,
            c"IsUninitializedHole(obj->RawFastPropertyAt(index))"
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5186);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureAccessorToNonExistingDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            unique_ptr_5186::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test,
                >::internal_new_191f6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

/// This test checks that the LookupIterator machinery involved in
/// JSObject::SetOwnPropertyIgnoreAttributes() does not try to migrate object
/// to a map with a property with None representation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // This test checks that the LookupIterator machinery involved in
        // JSObject::SetOwnPropertyIgnoreAttributes() does not try to migrate object
        // to a map with a property with None representation.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        TestWithNativeContext::RunJS::<Object, WithDefaultPlatformMixin<Test>, 0>(this as *mut TestWithNativeContext, c"function getter() { return 1; };function setter() {};var o = {};Object.defineProperty(o, 'foo',                       { get: getter, set: setter,                         configurable: true, enumerable: true});".as_ptr());
        let foo_str = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"foo".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ));
        let obj_name = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::InternalizeUtf8String(
            factory,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ));
        let obj_value = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle::<JSAny>::internal_new_T_674_84c5b::<JSGlobalObject>(Isolate::global_object(isolate)),
                DirectHandle::<Name>::new_T_669::<String_>(obj_name),
            )
            .ToHandleChecked(),
        );
        rt::check!(IsJSObject(obj_value.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsJSObject(*obj_value)");
        let obj =
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSObject>(obj_value, SourceLocation::CurrentIfDebug());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Map::NumberOfOwnDescriptors(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == obj->map()->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        rt::check!(
            IsAccessorPair(DescriptorArray::GetStrongValue(
                Map::instance_descriptors(
                    HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                        .op_arrow()
                )
                .op_arrow(),
                first
            )),
            V8_Fatal,
            c"IsAccessorPair( obj->map()->instance_descriptors()->GetStrongValue(first))"
        );
        let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            isolate,
        );
        JSObject::SetOwnPropertyIgnoreAttributes(obj, DirectHandle::<Name>::new_T_669::<String_>(foo_str), value, NONE)
            .Check();
        // Check that the property contains |value|.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            Map::NumberOfOwnDescriptors(
                HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)
                    .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == obj->map()->NumberOfOwnDescriptors()");
        let index = FieldIndex::ForDescriptor(
            HeapObject::map(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            first,
        );
        let the_value =
            JSObject::RawFastPropertyAt(obj.op_arrow().internal_op_arrow_const_e867b().op_arrow(), index).base;
        rt::check!(IsSmi_Tagged_Object(the_value), V8_Fatal, c"IsSmi(the_value)");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, Smi::ToInt(the_value));
        rt::check!(_cmp, V8_Fatal, c"42 == Smi::ToInt(the_value)");
    }
}

pub static FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b328);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureAccessorToNonExistingDataFieldHeavy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            unique_ptr_b328::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test,
                >::internal_new_a6ec9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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

pub unsafe fn CreateDummyOptimizedCode(isolate: *mut Isolate) -> Handle<Code> {
    let mut buffer = rt::room!([u8; 1]);
    let mut desc = CodeDesc::new();
    desc.buffer = &raw mut buffer as *mut u8;
    desc.buffer_size = rt::len(&raw const buffer) as i32;
    desc.instr_size = rt::len(&raw const buffer) as i32;
    {
        rt::local!(t_1, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::TURBOFAN_JS);
        Factory_CodeBuilder::Build(Factory_CodeBuilder::set_deoptimization_data(
            Factory_CodeBuilder::set_empty_source_position_table(Factory_CodeBuilder::set_is_turbofanned(t_1)),
            DeoptimizationData::Empty(isolate),
        ))
    }
}

pub unsafe fn CheckCodeObjectForDeopt(
    from: *const CRFTData,
    expected: *const CRFTData,
    code_field_type: DirectHandle<Code>,
    code_field_repr: DirectHandle<Code>,
    code_field_const: DirectHandle<Code>,
    expected_deopt: bool,
) {
    if !FieldType::Equals(
        (*from).type_.internal_op_deref_const_1055b(),
        (*expected).type_.internal_op_deref_const_1055b(),
    ) {
        let _cmp = CmpEQImpl_bool_bool(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_type.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_type->marked_for_deoptimization()");
    } else {
        rt::check!(
            !Code::marked_for_deoptimization(code_field_type.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code_field_type->marked_for_deoptimization()"
        );
    }
    if !(*from).representation.Equals((*expected).representation) {
        let _cmp = CmpEQImpl_bool_bool(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_repr.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_repr->marked_for_deoptimization()");
    } else {
        rt::check!(
            !Code::marked_for_deoptimization(code_field_repr.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code_field_repr->marked_for_deoptimization()"
        );
    }
    if !code_field_const.is_null() {
        if (*from).constness != (*expected).constness {
            let _cmp = CmpEQImpl_bool_bool(
                expected_deopt,
                Code::marked_for_deoptimization(code_field_const.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_const->marked_for_deoptimization()");
        } else {
            rt::check!(
                !Code::marked_for_deoptimization(
                    code_field_const.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                ),
                V8_Fatal,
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
pub unsafe fn TestGeneralizeField_i32(
    isolate: *mut Isolate,
    detach_property_at_index: i32,
    property_index: i32,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::check!(
        detach_property_at_index >= -1 && detach_property_at_index < kPropCount,
        V8_Fatal,
        c"detach_property_at_index >= -1 && detach_property_at_index < kPropCount"
    );
    let _cmp = CmpLTImpl_i32_i32(property_index, kPropCount);
    rt::check!(_cmp, V8_Fatal, c"property_index < kPropCount");
    let _cmp = CmpNEImpl_i32_i32(detach_property_at_index, property_index);
    rt::check!(_cmp, V8_Fatal, c"detach_property_at_index != property_index");
    let is_detached_map = detach_property_at_index >= 0;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    let mut detach_point_map = DirectHandle::<Map>::new();
    for i in 0..kPropCount {
        if i == property_index {
            map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        } else {
            map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                property_constness::kConst,
                Representation::Smi(),
                any_type,
            ));
            if i == detach_property_at_index {
                detach_point_map = map;
            }
        }
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    if is_detached_map {
        detach_point_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            detach_point_map,
            InternalIndex::new(detach_property_at_index as usize),
            property_kind::kData,
            NONE,
            Representation::Double(),
            any_type,
        ));
        Expectations::SetDataField(
            expectations,
            detach_property_at_index,
            property_constness::kConst,
            Representation::Double(),
            any_type,
        );
        rt::check!(
            Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_deprecated()"
        );
        rt::check!(
            Expectations::Check_i32(
                expectations,
                detach_point_map.internal_op_deref_const_6bcd5(),
                Map::NumberOfOwnDescriptors(detach_point_map.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            ),
            V8_Fatal,
            c"expectations.Check(*detach_point_map, detach_point_map->NumberOfOwnDescriptors())"
        );
    }
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            InternalIndex::new(property_index as usize),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
        isolate,
        map,
        InternalIndex::new(property_index as usize),
        property_kind::kData,
        NONE,
        (*to).representation,
        (*to).type_,
    ));
    Expectations::SetDataField(
        expectations,
        property_index,
        (*expected).constness,
        (*expected).representation,
        (*expected).type_,
    );
    rt::check!(
        !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!new_map->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*new_map)"
    );
    let should_deopt: bool = if is_detached_map {
        rt::check!(
            !Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_stable()"
        );
        rt::check!(
            Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_deprecated()"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        expected_alert == kFieldOwnerDependency
            && !Map::is_deprecated(field_owner.internal_op_arrow_const_e867b().op_arrow())
    } else if expected_alert == kDeprecation {
        rt::check!(
            !Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_stable()"
        );
        rt::check!(
            Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_deprecated()"
        );
        rt::check!(
            Map::is_deprecated(field_owner.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"field_owner->is_deprecated()"
        );
        false
    } else {
        rt::check!(
            !Map::is_deprecated(field_owner.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!field_owner->is_deprecated()"
        );
        // Map did not change, must be left stable.
        rt::check!(
            Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_stable()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        expected_alert == kFieldOwnerDependency
    };
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
        should_deopt,
    );
    // Check that all previous maps are not stable.
    let mut tmp = new_map.internal_op_deref_const_6bcd5();
    loop {
        let back = Tagged_Object::new_TaggedImpl_1_usize(Map::GetBackPointer(tmp.op_arrow()).base);
        if IsUndefined(back) {
            break;
        }
        tmp = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(back, SourceLocation::CurrentIfDebug());
        rt::check!(!Map::is_stable(tmp.op_arrow()), V8_Fatal, c"!tmp->is_stable()");
    }
    // Update all deprecated maps and check that they are now the same.
    let updated_map = Map::Update(isolate, map);
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        new_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    CheckMigrationTarget(isolate, map.internal_op_deref_const_6bcd5(), updated_map.internal_op_deref_const_6bcd5());
}

pub unsafe fn TestGeneralizeField(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    // Check the cases when the map being reconfigured is a part of the
    // transition tree.
    let mut indices: [i32; 3] = [0, 2, kPropCount - 1];
    let mut i: i32 = 0;
    while i < rt::len(&raw const indices) as i32 {
        TestGeneralizeField_i32(
            isolate,
            -1,
            *(&raw mut indices as *mut i32).offset(i as isize),
            from,
            to,
            expected,
            expected_alert,
        );
        i = i.wrapping_add(1);
    }
    if !(*from).representation.IsNone() {
        // Check the cases when the map being reconfigured is NOT a part of the
        // transition tree. "None -> anything" representation changes make sense
        // only for "attached" maps.
        let mut indices2: [i32; 2] = [0, kPropCount - 1];
        let mut i: i32 = 0;
        while i < rt::len(&raw const indices2) as i32 {
            TestGeneralizeField_i32(
                isolate,
                *(&raw mut indices2 as *mut i32).offset(i as isize),
                2,
                from,
                to,
                expected,
                expected_alert,
            );
            i = i.wrapping_add(1);
        }
        // Check that reconfiguration to the very same field works correctly.
        let data = *from;
        TestGeneralizeField_i32(isolate, -1, 2, &raw const data, &raw const data, &raw const data, kNoAlert);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a5c7);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            unique_ptr_a5c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test>::internal_new_01729(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f71);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            unique_ptr_9f71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test>::internal_new_5056d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_53c6_a53c6);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            __Cr_unique_ptr_53c6_a53c6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test>::internal_new_2b08c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6998);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            unique_ptr_6998::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test,
                >::internal_new_36bf8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let mut new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let expected_type = any_type;
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
            kFieldOwnerDependency,
        );
        current_type = expected_type;
        new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            kNoAlert,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8fa4_28fa4);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeHeapObjectFieldToHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            __Cr_unique_ptr_8fa4_28fa4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test,
                >::internal_new_40931());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeHeapObjectFieldToHeapObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test),
    pub Setup:
        unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        // None -> Smi representation change is trivial.
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::None_(),
                type_: none_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f70a);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeNoneFieldToSmi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            unique_ptr_f70a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test>::internal_new_dae9a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeNoneFieldToSmi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        // None -> Double representation change is NOT trivial.
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::None_(),
                type_: none_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_63e9);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeNoneFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            unique_ptr_63e9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test>::internal_new_c222b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeNoneFieldToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        // None -> HeapObject representation change is trivial.
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::None_(),
                type_: none_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb61);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeNoneFieldToHeapObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            unique_ptr_fb61::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test,
                >::internal_new_bffce());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeNoneFieldToHeapObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        // None -> HeapObject representation change is trivial.
        TestGeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::None_(),
                type_: none_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf09);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeNoneFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            unique_ptr_bf09::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test>::internal_new_39fa7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

//
// A set of tests for field generalization case with kAccessor properties.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_vtable {
        destroy: FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_VTABLE.0.0.slots
                as *const rt::Table;
        //
        // A set of tests for field generalization case with kAccessor properties.
        //
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(CreateAccessorPair(isolate, true, true));
        let kAccessorProp = kPropCount / 2;
        rt::local!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        let mut map = initial_map;
        for i in 0..kPropCount {
            if i == kAccessorProp {
                map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(
                    expectations,
                    map,
                    NONE,
                    pair,
                ));
            } else {
                map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                    expectations,
                    map,
                    NONE,
                    property_constness::kMutable,
                    Representation::Smi(),
                    any_type,
                ));
            }
        }
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        rt::check!(
            Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*map)"
        );
        // Create new maps by generalizing representation of propX field.
        let mut maps = array_DirectHandle_Map_7::__Cr_new_a448e();
        for i in 0..kPropCount {
            if i == kAccessorProp {
                // Skip accessor property reconfiguration.
                *array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize) =
                    *array_DirectHandle_Map_7::op_index(&raw mut maps, i.wrapping_sub(1) as usize);
                continue;
            }
            let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
                isolate,
                map,
                InternalIndex::new(i as usize),
                property_kind::kData,
                NONE,
                Representation::Double(),
                any_type,
            ));
            *array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize) = new_map;
            Expectations::SetDataField(
                expectations,
                i,
                property_constness::kMutable,
                Representation::Double(),
                any_type,
            );
            rt::check!(
                !Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!map->is_stable()"
            );
            rt::check!(
                Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"map->is_deprecated()"
            );
            let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                map.internal_op_deref_const_6bcd5(),
                new_map.internal_op_deref_const_6bcd5(),
            );
            rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
            rt::check!(
                i == 0
                    || Map::is_deprecated(
                        (*array_DirectHandle_Map_7::op_index(&raw mut maps, i.wrapping_sub(1) as usize))
                            .op_arrow()
                            .internal_op_arrow_const_e867b()
                            .op_arrow()
                    ),
                V8_Fatal,
                c"i == 0 || maps[i - 1]->is_deprecated()"
            );
            rt::check!(
                !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                V8_Fatal,
                c"!new_map->is_deprecated()"
            );
            rt::check!(
                Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations.Check(*new_map)"
            );
        }
        let active_map = *array_DirectHandle_Map_7::op_index(&raw mut maps, (kPropCount - 1) as usize);
        rt::check!(
            !Map::is_deprecated(active_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!active_map->is_deprecated()"
        );
        // Update all deprecated maps and check that they are now the same.
        let mut updated_map = Map::Update(isolate, map);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            active_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(isolate, map.internal_op_deref_const_6bcd5(), updated_map.internal_op_deref_const_6bcd5());
        for i in 0..kPropCount {
            updated_map = Map::Update(isolate, *array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize));
            let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                active_map.internal_op_deref_const_6bcd5(),
                updated_map.internal_op_deref_const_6bcd5(),
            );
            rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
            CheckMigrationTarget(
                isolate,
                (*array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize)).internal_op_deref_const_6bcd5(),
                updated_map.internal_op_deref_const_6bcd5(),
            );
        }
    }
}

pub static FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_test_info_() {
    *FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a441);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GeneralizeFieldWithAccessorProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            unique_ptr_a441::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test,
                >::internal_new_d65c2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
pub unsafe fn TestReconfigureDataFieldAttribute_GeneralizeField(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let kSplitProp = kPropCount / 2;
    rt::local!(expectations2, Expectations);
    Expectations::ctor(expectations2, isolate);
    let mut map2 = initial_map;
    for _ in 0..kSplitProp {
        map2 = Expectations::FollowDataTransition(
            expectations2,
            map2,
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        expectations2,
        map2,
        READ_ONLY,
        (*to).constness,
        (*to).representation,
        (*to).type_,
    ));
    for _ in kSplitProp.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations2,
            map2,
            NONE,
            (*to).constness,
            (*to).representation,
            (*to).type_,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let code_src_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            InternalIndex::new(kSplitProp as usize),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            map2.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            InternalIndex::new(kSplitProp as usize),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_src_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_src_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be mosly left unchanged but marked unstable and if the
    // source property was constant it should also be transitioned to kMutable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        !Code::marked_for_deoptimization(code_src_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    rt::check!(
        Expectations::Check(expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    for i in kSplitProp..kPropCount {
        Expectations::SetDataField(
            expectations,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
    }
    if expected_alert == kDeprecation {
        // |map| should be deprecated and |new_map| should match new expectations.
        rt::check!(
            Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_deprecated()"
        );
        rt::check!(
            !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code_field_type->marked_for_deoptimization()"
        );
        rt::check!(
            !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code_field_repr->marked_for_deoptimization()"
        );
        rt::check!(
            !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!code_field_const->marked_for_deoptimization()"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*new_map)"
        );
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::Update(isolate, map);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            new_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
        CheckMigrationTarget(isolate, map.internal_op_deref_const_6bcd5(), updated_map.internal_op_deref_const_6bcd5());
    } else {
        rt::check!(
            expected_alert == kFieldOwnerDependency || expected_alert == kNoAlert,
            V8_Fatal,
            c"expected_alert == kFieldOwnerDependency || expected_alert == kNoAlert"
        );
        // In case of in-place generalization |map| should be returned as a result
        // of the property reconfiguration, respective field types should be
        // generalized and respective code dependencies should be invalidated.
        // |map| should be NOT deprecated and it should match new expectations.
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        let expect_deopt = expected_alert == kFieldOwnerDependency;
        CheckCodeObjectForDeopt(
            from,
            expected,
            DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
            DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
            DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
            expect_deopt,
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*new_map)"
        );
        let updated_map = Map::Update(isolate, map);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            new_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            kDeprecation,
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7972_ac5accce738d7972);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            __Cr_unique_ptr_7972_ac5accce738d7972::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test,
                >::internal_new_8134a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea6b);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            unique_ptr_ea6b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test,
                >::internal_new_376ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_test_info_()
{
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6d6e);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            unique_ptr_6d6e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test,
                >::internal_new_ac49e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_VTABLE: rt::Const<
    (rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let mut new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
            kFieldOwnerDependency,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
            kFieldOwnerDependency,
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            kNoAlert,
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            kNoAlert,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            kNoAlert,
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cf07);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            unique_ptr_cf07::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test,
                >::internal_new_0dc1c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjFieldToHeapObj_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test),
    pub SetUp:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_VTABLE:
    rt::Const<(
        rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureDataFieldAttribute_GeneralizeField(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
            kFieldOwnerDependency,
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_539c);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            unique_ptr_539c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test,
                >::internal_new_fe8c2());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

/// Checks that given |map| is NOT deprecated, equals to given |new_map| and
/// matches expectations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CheckSameMap {
    pub _empty: u8,
}

impl CheckSameMap {
    #[inline]
    pub unsafe fn Check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        // |map| was not reconfigured, therefore it should stay stable.
        rt::check!(
            Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_stable()"
        );
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*new_map)"
        );
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::Update(isolate, map);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            new_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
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
    pub unsafe fn Check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(
            Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.Check(*map)"
        );
        rt::check!(
            Map::is_stable(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"new_map->is_stable()"
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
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
    pub unsafe fn Check(
        this: *mut Self,
        isolate: *mut Isolate,
        map: DirectHandle<Map>,
        new_map: DirectHandle<Map>,
        expectations: *const Expectations,
    ) {
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            map.internal_op_deref_const_6bcd5(),
            new_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(
            IsUndefined_Tagged_HeapObject(Map::GetBackPointer(
                new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()
            )),
            V8_Fatal,
            c"IsUndefined(new_map->GetBackPointer())"
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Expectations::CheckNormalized(expectations, new_map.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations.CheckNormalized(*new_map)"
        );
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
pub unsafe fn TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckNormalize(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckNormalize,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckNormalize::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_7dbe9(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_31d60(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_364ef(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_f76dc(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_34ef0(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckUnrelated,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    CheckUnrelated::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_465f1(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckUnrelated,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex = kPropCount - 2;
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map1 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 1, &raw mut expectations1, map1);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map1 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map1->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map1->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    map2 = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::AddPropertyAtBranch(config, 2, &raw mut expectations2, map2);
    for _ in kCustomPropIndex.wrapping_add(1)..kPropCount {
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle::<Map>::internal_new_T_674_f08ef(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(&raw const expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    CheckUnrelated::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_VTABLE: rt::Const<
    (rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        // Two branches are "compatible" so the |map1| should NOT be deprecated.
        let mut checker = rt::room!(CheckSameMap);
        field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_7dbe9(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_test_info_()
{
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f05);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            unique_ptr_5f05::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test,
                >::internal_new_dfa4c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig {
    pub js_func_: Handle<JSFunction>,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func_: Handle::<JSFunction>::new() };
        let factory = Isolate::factory(isolate);
        this.js_func_ = Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        // Add the same data constant property at both transition tree branches.
        Expectations::AddDataConstant(
            expectations,
            map,
            NONE,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).js_func_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test),
    pub SetUp:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_f76dc(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_test_info_
        .start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0820_b0820);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1649,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1649,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1649,
            ),
            __Cr_unique_ptr_0820_b0820::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test,
                >::internal_new_dbfa6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig
{
    pub js_func1_: Handle<JSFunction>,
    pub js_func2_: Handle<JSFunction>,
    pub function_type_: DirectHandle<FieldType>,
}

impl
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig
{
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            js_func1_: Handle::<JSFunction>::new(),
            js_func2_: Handle::<JSFunction>::new(),
            function_type_: DirectHandle::<FieldType>::new(),
        };
        let factory = Isolate::factory(isolate);
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        );
        let sloppy_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyInitialMap(
            isolate,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_map(isolate)),
        ));
        let info =
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
                factory,
                MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
                builtin::Illegal,
                0,
                kDontAdapt,
                function_kind::kNormalFunction,
            ));
        this.function_type_ = FieldType::Class_DirectHandle_Map(sloppy_map, isolate);
        rt::check!(
            Map::is_stable(sloppy_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"sloppy_map->is_stable()"
        );
        {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                info,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
            );
            this.js_func1_ = Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(t_1, sloppy_map));
        }
        {
            rt::local!(t_2, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_2,
                isolate,
                info,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
            );
            this.js_func2_ = Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(t_2, sloppy_map));
        }
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        let js_func = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(*if branch_id == 1 {
            &raw mut (*this).js_func1_
        } else {
            &raw mut (*this).js_func2_
        });
        Expectations::AddDataConstant(expectations, map, NONE, js_func)
    }

    #[inline]
    pub unsafe fn UpdateExpectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        Expectations::SetDataField(
            expectations,
            property_index,
            property_constness::kConst,
            Representation::HeapObject(),
            (*this).function_type_,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_vtable {
    pub destroy: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ),
    pub delete: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ),
    pub SetUp: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ),
    pub TearDown: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ),
    pub TestBody: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_34ef0(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_test_info_
        .start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_638d);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1699,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1699,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1699,
            ),
            unique_ptr_638d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test>>(TestFactoryImpl::<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test>::internal_new_554e7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig
{
    pub js_func_: Handle<JSFunction>,
    pub pair_: Handle<AccessorPair>,
}

impl
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig
{
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func_: Handle::<JSFunction>::new(), pair_: Handle::<AccessorPair>::new() };
        let factory = Isolate::factory(isolate);
        this.js_func_ = Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        );
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            Expectations::AddDataConstant(
                expectations,
                map,
                NONE,
                DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).js_func_),
            )
        } else {
            DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(
                expectations,
                map,
                NONE,
                DirectHandle::<AccessorPair>::internal_new_T_674_f08ef((*this).pair_),
            ))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test),
    pub SetUp:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_VTABLE:
    rt::Const<(
        rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        let mut checker = rt::room!(CheckSameMap);
        field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_31d60(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eae8);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            unique_ptr_eae8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test,
                >::internal_new_c07ea());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig
{
    pub pair_: Handle<AccessorPair>,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair_: Handle::<AccessorPair>::new() };
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        // Add the same accessor constant property at both transition tree
        // branches.
        DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(
            expectations,
            map,
            NONE,
            DirectHandle::<AccessorPair>::internal_new_T_674_f08ef((*this).pair_),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test),
    pub SetUp:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_VTABLE:
    rt::Const<(
        rt::VTable<FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_vtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        if IS_ACCESSOR_FIELD_SUPPORTED {
            let mut checker = rt::room!(CheckSameMap);
            field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_364ef(isolate, &raw mut config, &raw mut checker);
        } else {
            // Currently we have a normalize case.
            let mut checker = rt::room!(CheckNormalize);
            TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckNormalize(
                isolate,
                &raw mut config,
                &raw mut checker,
            );
        }
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e6f7);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1763,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1763,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1763,
            ),
            unique_ptr_e6f7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test,
                >::internal_new_c8dca());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig
{
    pub pair1_: Handle<AccessorPair>,
    pub pair2_: Handle<AccessorPair>,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair1_: Handle::<AccessorPair>::new(), pair2_: Handle::<AccessorPair>::new() };
        this.pair1_ = CreateAccessorPair(isolate, true, true);
        this.pair2_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        let pair = DirectHandle::<AccessorPair>::internal_new_T_674_f08ef(*if branch_id == 1 {
            &raw mut (*this).pair1_
        } else {
            &raw mut (*this).pair2_
        });
        DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(expectations, map, NONE, pair))
    }

    #[inline]
    pub unsafe fn UpdateExpectations(this: *mut Self, property_index: i32, expectations: *mut Expectations) {
        if IS_ACCESSOR_FIELD_SUPPORTED {
            Expectations::SetAccessorField(expectations, property_index);
        } else {
            // Currently we have a normalize case and ACCESSOR property becomes
            // ACCESSOR_CONSTANT.
            Expectations::SetAccessorConstant(
                expectations,
                property_index,
                DirectHandle::<AccessorPair>::internal_new_T_674_f08ef((*this).pair2_),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_vtable {
    pub destroy:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test),
    pub delete:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test),
    pub SetUp:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test),
    pub TearDown:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test),
    pub TestBody:
        unsafe fn(*mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_VTABLE:
    rt::Const<(
        rt::VTable<
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_vtable,
        >,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody:
            FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config = FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::new(isolate);
        // These are completely separate branches in transition tree.
        let mut checker = rt::room!(CheckUnrelated);
        field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_465f1(isolate, &raw mut config, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_test_info_:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_test_info_()
 {
    *FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5639);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1807,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1807,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1807,
            ),
            unique_ptr_5639::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test,
                >::internal_new_0f8ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig
{
    pub isolate_: *mut Isolate,
    pub pair_: Handle<AccessorPair>,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, pair_: Handle::<AccessorPair>::new() };
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddAccessorConstant(
                expectations,
                map,
                NONE,
                DirectHandle::<AccessorPair>::internal_new_T_674_f08ef((*this).pair_),
            ))
        } else {
            let any_type = FieldType::Any_Isolate_ptr((*this).isolate_);
            DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                property_constness::kConst,
                Representation::Smi(),
                any_type,
            ))
        }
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
pub unsafe fn TestReconfigureElementsKind_GeneralizeFieldInPlace(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
) {
    rt::local!(expectations, Expectations);
    Expectations::ctor_ElementsKind(expectations, isolate, PACKED_SMI_ELEMENTS);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = Factory::NewContextfulMapForCurrentContext(
        Isolate::factory(isolate),
        instance_types::JS_ARRAY_TYPE,
        JSArray::kHeaderSize,
        PACKED_SMI_ELEMENTS,
        0,
        allocation_type::kMap,
    );
    Map::SetConstructor(
        initial_map.internal_op_arrow_const_e867b().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(
            Isolate::object_function(isolate).internal_op_deref_const_a21ff().base.base,
        ),
        UPDATE_WRITE_BARRIER,
    );
    let mut map = initial_map;
    map = Expectations::AsElementsKind(expectations, map, PACKED_ELEMENTS);
    for _ in 0..kPropCount {
        map = Expectations::AddDataField(
            expectations,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    // Create another branch in transition tree (property at index |kDiffProp|
    // has different attributes), initialize expectations.
    let kDiffProp = kPropCount / 2;
    rt::local!(expectations2, Expectations);
    Expectations::ctor_ElementsKind(expectations2, isolate, PACKED_SMI_ELEMENTS);
    let mut map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(initial_map);
    for i in 0..kPropCount {
        if i == kDiffProp {
            map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations2,
                map2,
                NONE,
                (*to).constness,
                (*to).representation,
                (*to).type_,
            ));
        } else {
            map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations2,
                map2,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        }
    }
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    rt::check!(
        Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map2->is_stable()"
    );
    rt::check!(
        Expectations::Check(expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(map.internal_op_arrow_const_e867b().op_arrow(), InternalIndex::new(kDiffProp as usize)),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Reconfigure elements kinds of |map2|, which should generalize
    // representations in |map|.
    let new_map: DirectHandle<Map> = {
        rt::local!(t_1, MapUpdater);
        MapUpdater::ctor(t_1, isolate, map2);
        MapUpdater::ReconfigureElementsKind(t_1, PACKED_ELEMENTS)
    };
    // |map2| should be left unchanged but marked unstable.
    rt::check!(
        !Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_stable()"
    );
    rt::check!(
        !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map2->is_deprecated()"
    );
    let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
        map2.internal_op_deref_const_6bcd5(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        Expectations::Check(expectations2, map2.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations2.Check(*map2)"
    );
    // In case of in-place generalization |map| should be returned as a result of
    // the elements kind reconfiguration, respective field types should be
    // generalized and respective code dependencies should be invalidated.
    // |map| should be NOT deprecated and it should match new expectations.
    Expectations::SetDataField(
        expectations,
        kDiffProp,
        (*expected).constness,
        (*expected).representation,
        (*expected).type_,
    );
    rt::check!(!Map::is_deprecated(map.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        map.internal_op_deref_const_a21ff(),
        new_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
    let _cmp = CmpEQImpl_bool_bool(
        IsGeneralizableTo_PropertyConstness((*to).constness, (*from).constness),
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"IsGeneralizableTo(to.constness, from.constness) == !code_field_const->marked_for_deoptimization()"
    );
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::new(),
        false,
    );
    rt::check!(
        !Map::is_deprecated(new_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!new_map->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations, new_map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*new_map)"
    );
    let updated_map = Map::Update(isolate, DirectHandle::<Map>::internal_new_T_674_f08ef(map));
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        new_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    // Ensure Map::FindElementsKindTransitionedMap() is able to find the
    // transitioned map.
    let mut map_list: [DirectHandle<Map>; 1] = [updated_map];
    let transitioned_map = Map::FindElementsKindTransitionedMap(
        map2.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        isolate,
        span_DirectHandle_Map::__Cr_new_T_452_e3f5f::<1>(&raw mut map_list),
        concurrency_mode::kSynchronous,
    );
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(updated_map.internal_op_deref_const_6bcd5(), transitioned_map);
    rt::check!(_cmp, V8_Fatal, c"*updated_map == transitioned_map");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2895);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureElementsKind_GeneralizeSmiFieldToDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            unique_ptr_2895::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test,
                >::internal_new_8538c());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7cb6);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureElementsKind_GeneralizeSmiFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            unique_ptr_7cb6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test,
                >::internal_new_139f3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeSmiFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Double(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_19d1);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureElementsKind_GeneralizeDoubleFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            unique_ptr_19d1::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test,
                >::internal_new_12334());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeDoubleFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let mut new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        let expected_type = any_type;
        // Check generalizations that trigger deopts.
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: current_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: expected_type,
            },
        );
        current_type = expected_type;
        // Check generalizations that do not trigger deopts.
        new_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
        );
        // PropertyConstness::kConst to PropertyConstness::kMutable migration does
        // not create a new map, therefore trivial generalization.
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: new_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: any_type,
            },
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b026);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            unique_ptr_b026::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test,
                >::internal_new_96de0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjFieldToHeapObj_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            isolate,
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kConst,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
        TestReconfigureElementsKind_GeneralizeFieldInPlace(
            isolate,
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::HeapObject(),
                type_: value_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Smi(),
                type_: any_type,
            },
            &CRFTData {
                constness: property_constness::kMutable,
                representation: Representation::Tagged(),
                type_: any_type,
            },
        );
    }
}

pub static FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fad8);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            unique_ptr_fad8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<
                        FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test,
                    >,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test,
                >::internal_new_beac8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

//
// A set of tests checking split map deprecation.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_vtable {
        destroy: FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_VTABLE.0.0.slots
                as *const rt::Table;
        //
        // A set of tests checking split map deprecation.
        //
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        rt::local!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
        let mut map = initial_map;
        for _ in 0..kPropCount {
            map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                property_constness::kMutable,
                Representation::Smi(),
                any_type,
            ));
        }
        rt::check!(
            !Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->is_deprecated()"
        );
        rt::check!(
            Map::is_stable(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_stable()"
        );
        // Generalize representation of property at index |kSplitProp|.
        let kSplitProp = kPropCount / 2;
        let mut split_map = DirectHandle::<Map>::new();
        let mut map2 = initial_map;
        for i in 0..kSplitProp.wrapping_add(1) {
            if i == kSplitProp {
                split_map = map2;
            }
            let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"prop".as_ptr(),
                i,
            );
            let target =
                MaybeDirectHandle::<Map>::internal_new_T_271_1b3f5(TransitionsAccessor::SearchTransition_Isolate_ptr(
                    isolate,
                    map2,
                    internal_Tagged_c3d49::<Name, Tagged_HeapObject>::internal_new_T_768_2b277::<String_>(
                        name.internal_op_deref_const_6bcd5(),
                    ),
                    property_kind::kData,
                    NONE,
                ));
            rt::check!(!target.is_null(), V8_Fatal, c"!target.is_null()");
            map2 = target.ToHandleChecked();
        }
        map2 = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map2,
            InternalIndex::new(kSplitProp as usize),
            property_kind::kData,
            NONE,
            Representation::Double(),
            any_type,
        ));
        Expectations::SetDataField(
            expectations,
            kSplitProp,
            property_constness::kMutable,
            Representation::Double(),
            any_type,
        );
        rt::check!(
            Expectations::Check_i32(expectations, split_map.internal_op_deref_const_6bcd5(), kSplitProp),
            V8_Fatal,
            c"expectations.Check(*split_map, kSplitProp)"
        );
        rt::check!(
            Expectations::Check_i32(expectations, map2.internal_op_deref_const_6bcd5(), kSplitProp.wrapping_add(1)),
            V8_Fatal,
            c"expectations.Check(*map2, kSplitProp + 1)"
        );
        // At this point |map| should be deprecated and disconnected from the
        // transition tree.
        rt::check!(
            Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->is_deprecated()"
        );
        rt::check!(
            !Map::is_deprecated(split_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!split_map->is_deprecated()"
        );
        rt::check!(
            Map::is_stable(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map2->is_stable()"
        );
        rt::check!(
            !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map2->is_deprecated()"
        );
        // Fill in transition tree of |map2| so that it can't have more transitions.
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions {
            rt::check!(
                TransitionsAccessor::CanHaveMoreTransitions(isolate, map2),
                V8_Fatal,
                c"TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
            );
            let name = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::MakeName(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"foo".as_ptr(),
                i,
            );
            Map::CopyWithField(
                isolate,
                map2,
                DirectHandle::<Name>::new_T_669::<String_>(name),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Smi(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
        }
        rt::check!(
            !TransitionsAccessor::CanHaveMoreTransitions(isolate, map2),
            V8_Fatal,
            c"!TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
        );
        // Try to update |map|, since there is no place for propX transition at |map2|
        // |map| should become normalized.
        let updated_map = Map::Update(isolate, map);
        let mut checker = rt::room!(CheckNormalize);
        CheckNormalize::Check(&raw mut checker, isolate, map2, updated_map, expectations);
    }
}

pub static FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_test_info_() {
    *FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_70bc);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReconfigurePropertySplitMapTransitionsOverflow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            unique_ptr_70bc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test,
                >::internal_new_28a24());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
/// UpdateDirectionCheck::kFwd checks if updates to map_a propagate to map_b,
/// whereas UpdateDirectionCheck::kBwd checks if updates to map_b propagate back
/// to map_a.
///
pub type UpdateDirectionCheck = i32;
pub mod update_direction_check {
    pub const kFwd: i32 = 0;
    pub const kBwd: i32 = 1;
}

pub unsafe fn field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_1d5ba(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_a.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    rt::check!(
        Map::owns_descriptors(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map_a->owns_descriptors()"
    );
    let mut map_b =
        FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            &raw mut expectations_b,
        );
    // |map| should still match expectations.
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    rt::check!(
        !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_b->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_b.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; kPropCount as usize]);
    rt::construct_array(updated_maps as *mut DirectHandle<Map>, rt::len(updated_maps), |e_1| {
        *e_1 = DirectHandle::<Map>::new()
    });
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle::<Map>::internal_new_T_674_f08ef(map_a);
        let mut new_map_b = DirectHandle::<Map>::internal_new_T_674_f08ef(map_b);
        let map_to_change =
            DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
                &raw mut map_a
            } else {
                &raw mut map_b
            });
        let changed_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(updated_maps as *mut DirectHandle<Map>).offset(i as isize) = changed_map;
        Expectations::SetDataField(
            expectations_a,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        Expectations::SetDataField(
            &raw mut expectations_b,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        if direction == update_direction_check::kFwd {
            new_map_a = changed_map;
            rt::check!(
                Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(Map::prototype(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_to_change.internal_op_deref_const_6bcd5(),
                    changed_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(updated_maps as *mut DirectHandle<Map>).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    changed_map.internal_op_deref_const_6bcd5(),
                    changed_map2.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle::<Map>::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_a.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_b.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(
                        new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    )),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(
                    !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_a->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(
                    !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_b->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
            }
            kNoAlert => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
        expected_alert == kFieldOwnerDependency,
    );
    let active_map = (*updated_maps)[6];
    let old_map = DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        active_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.internal_op_deref_const_a21ff(), updated_map.internal_op_deref_const_6bcd5());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(updated_maps as *mut DirectHandle<Map>).offset(i as isize));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            active_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(updated_maps as *mut DirectHandle<Map>).offset(i as isize)).internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_6fbfc(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_a.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    rt::check!(
        Map::owns_descriptors(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map_a->owns_descriptors()"
    );
    let mut map_b =
        FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            &raw mut expectations_b,
        );
    // |map| should still match expectations.
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    rt::check!(
        !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_b->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_b.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; kPropCount as usize]);
    rt::construct_array(updated_maps as *mut DirectHandle<Map>, rt::len(updated_maps), |e_1| {
        *e_1 = DirectHandle::<Map>::new()
    });
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle::<Map>::internal_new_T_674_f08ef(map_a);
        let mut new_map_b = DirectHandle::<Map>::internal_new_T_674_f08ef(map_b);
        let map_to_change =
            DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
                &raw mut map_a
            } else {
                &raw mut map_b
            });
        let changed_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(updated_maps as *mut DirectHandle<Map>).offset(i as isize) = changed_map;
        Expectations::SetDataField(
            expectations_a,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        Expectations::SetDataField(
            &raw mut expectations_b,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        if direction == update_direction_check::kFwd {
            new_map_a = changed_map;
            rt::check!(
                Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(Map::prototype(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_to_change.internal_op_deref_const_6bcd5(),
                    changed_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(updated_maps as *mut DirectHandle<Map>).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    changed_map.internal_op_deref_const_6bcd5(),
                    changed_map2.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle::<Map>::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_a.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_b.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(
                        new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    )),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(
                    !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_a->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(
                    !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_b->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
            }
            kNoAlert => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
        expected_alert == kFieldOwnerDependency,
    );
    let active_map = (*updated_maps)[6];
    let old_map = DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        active_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.internal_op_deref_const_a21ff(), updated_map.internal_op_deref_const_6bcd5());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(updated_maps as *mut DirectHandle<Map>).offset(i as isize));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            active_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(updated_maps as *mut DirectHandle<Map>).offset(i as isize)).internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_a.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    rt::check!(
        Map::owns_descriptors(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map_a->owns_descriptors()"
    );
    let mut map_b =
        FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            &raw mut expectations_b,
        );
    // |map| should still match expectations.
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    rt::check!(
        !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_b->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_b.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; kPropCount as usize]);
    rt::construct_array(updated_maps as *mut DirectHandle<Map>, rt::len(updated_maps), |e_1| {
        *e_1 = DirectHandle::<Map>::new()
    });
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle::<Map>::internal_new_T_674_f08ef(map_a);
        let mut new_map_b = DirectHandle::<Map>::internal_new_T_674_f08ef(map_b);
        let map_to_change =
            DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
                &raw mut map_a
            } else {
                &raw mut map_b
            });
        let changed_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(updated_maps as *mut DirectHandle<Map>).offset(i as isize) = changed_map;
        Expectations::SetDataField(
            expectations_a,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        Expectations::SetDataField(
            &raw mut expectations_b,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        if direction == update_direction_check::kFwd {
            new_map_a = changed_map;
            rt::check!(
                Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(Map::prototype(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_to_change.internal_op_deref_const_6bcd5(),
                    changed_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(updated_maps as *mut DirectHandle<Map>).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    changed_map.internal_op_deref_const_6bcd5(),
                    changed_map2.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle::<Map>::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_a.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_b.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(
                        new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    )),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(
                    !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_a->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(
                    !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_b->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
            }
            kNoAlert => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
        expected_alert == kFieldOwnerDependency,
    );
    let active_map = (*updated_maps)[6];
    let old_map = DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        active_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.internal_op_deref_const_a21ff(), updated_map.internal_op_deref_const_6bcd5());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(updated_maps as *mut DirectHandle<Map>).offset(i as isize));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            active_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(updated_maps as *mut DirectHandle<Map>).offset(i as isize)).internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
    direction: UpdateDirectionCheck,
) {
    rt::local!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_a.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    let mut expectations_b = *expectations_a;
    // Apply some special transition to |map|.
    rt::check!(
        Map::owns_descriptors(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"map_a->owns_descriptors()"
    );
    let mut map_b =
        FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle::<Map>::internal_new_T_674_f08ef(map_a),
            &raw mut expectations_b,
        );
    // |map| should still match expectations.
    rt::check!(
        !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_a->is_deprecated()"
    );
    rt::check!(
        Expectations::Check(expectations_a, map_a.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_a.Check(*map_a)"
    );
    rt::check!(
        !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!map_b->is_deprecated()"
    );
    rt::check!(Map::is_stable(map_b.internal_op_arrow_const_e867b().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.internal_op_deref_const_a21ff()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle::<Union_Map_PropertyCell_1f90>::new_T_172::<Map>(field_owner),
        Flags::<u32, u32>::base_new_T_a7beb(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    rt::local!(updated_maps, [DirectHandle<Map>; kPropCount as usize]);
    rt::construct_array(updated_maps as *mut DirectHandle<Map>, rt::len(updated_maps), |e_1| {
        *e_1 = DirectHandle::<Map>::new()
    });
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle::<Map>::internal_new_T_674_f08ef(map_a);
        let mut new_map_b = DirectHandle::<Map>::internal_new_T_674_f08ef(map_b);
        let map_to_change =
            DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
                &raw mut map_a
            } else {
                &raw mut map_b
            });
        let changed_map = DirectHandle::<Map>::internal_new_T_674_f08ef(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(updated_maps as *mut DirectHandle<Map>).offset(i as isize) = changed_map;
        Expectations::SetDataField(
            expectations_a,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        Expectations::SetDataField(
            &raw mut expectations_b,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
        if direction == update_direction_check::kFwd {
            new_map_a = changed_map;
            rt::check!(
                Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .base
            .base
            .op_ne::<1>(Map::prototype(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
            // TODO(olivf) Prototype transitions do not propagate any changes back to
            // their "true" root map.
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_to_change.internal_op_deref_const_6bcd5(),
                    changed_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(updated_maps as *mut DirectHandle<Map>).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .internal_op_arrow_const_e867b()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    changed_map.internal_op_deref_const_6bcd5(),
                    changed_map2.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle::<Map>::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_a.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).internal_ToHandle_T_const_35_257d1(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    new_map_b.internal_op_deref_const_6bcd5(),
                    tmp_map.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(
                        new_map_b.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    )),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(
                    !Map::is_deprecated(map_a.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_a->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_a.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(
                    !Map::is_deprecated(map_b.internal_op_arrow_const_e867b().op_arrow()),
                    V8_Fatal,
                    c"!map_b->is_deprecated()"
                );
                let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_b.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
                    map_b.internal_op_deref_const_a21ff(),
                    new_map_a.internal_op_deref_const_6bcd5(),
                );
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.internal_op_deref_const_6bcd5()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
            }
            kNoAlert => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_type),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_repr),
        DirectHandle::<Code>::internal_new_T_674_f08ef(code_field_const),
        expected_alert == kFieldOwnerDependency,
    );
    let active_map = (*updated_maps)[6];
    let old_map = DirectHandle::<Map>::internal_new_T_674_f08ef(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
        active_map.internal_op_deref_const_6bcd5(),
        updated_map.internal_op_deref_const_6bcd5(),
    );
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.internal_op_deref_const_a21ff(), updated_map.internal_op_deref_const_6bcd5());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(updated_maps as *mut DirectHandle<Map>).offset(i as isize));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            active_map.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(updated_maps as *mut DirectHandle<Map>).offset(i as isize)).internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
    }
}

pub unsafe fn field_type_tracking_unittest_TestMultipleElementsKindTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_UpdateDirectionCheck_68cc4(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
    direction: UpdateDirectionCheck,
) {
    let value_type = FieldType::Class_DirectHandle_Map(
        DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
        isolate,
    );
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_1d5ba(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, direction);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_1d5ba(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, direction);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_1d5ba(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, direction);
}

pub unsafe fn field_type_tracking_unittest_TestMultipleElementsKindTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_UpdateDirectionCheck_f8aac(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig,
    direction: UpdateDirectionCheck,
) {
    let value_type = FieldType::Class_DirectHandle_Map(
        DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
        isolate,
    );
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_6fbfc(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, direction);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_6fbfc(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, direction);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_6fbfc(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, direction);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_vtable {
        destroy: FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig;
            3] = [
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                FROZEN,
                FactoryBase::<Factory>::internal_frozen_symbol_15c70(factory as *mut FactoryBase<Factory>),
                HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                SEALED,
                FactoryBase::<Factory>::internal_sealed_symbol_699b0(factory as *mut FactoryBase<Factory>),
                HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                NONE,
                FactoryBase::<Factory>::internal_nonextensible_symbol_86afb(factory as *mut FactoryBase<Factory>),
                HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        {
            let mut t_1 = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t_1 as *mut UpdateDirectionCheck) = update_direction_check::kFwd;
            *(&raw mut t_1 as *mut UpdateDirectionCheck).add(1) = update_direction_check::kBwd;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const UpdateDirectionCheck, __size_: 2 };
            for direction in rt::each(range_1.begin(), range_1.end()) {
                let mut i: usize = 0;
                while i < rt::len(&raw const configs) {
                    field_type_tracking_unittest_TestMultipleElementsKindTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_UpdateDirectionCheck_f8aac(isolate, (&raw mut configs as *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig).add(i), *direction);
                    i = i.wrapping_add(1);
                }
            }
        }
    }
}

pub static FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_test_info_() {
    *FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32f4);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ElementsKindTransitionFromMapOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            unique_ptr_32f4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test,
                >::internal_new_aa86d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
    pub isolate: *mut Isolate,
    pub attributes: PropertyAttributes,
    pub symbol: Handle<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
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
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        Expectations::SetElementsKind(expectations, (*this).elements_kind);
        Expectations::ChangeAttributesForAllProperties(expectations, (*this).attributes);
        Map::CopyForPreventExtensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef((*this).symbol),
            c"CopyForPreventExtensions".as_ptr(),
            false,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_vtable {
        destroy: FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig; 3] = [FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, FROZEN, FactoryBase::<Factory>::internal_frozen_symbol_15c70(factory as *mut FactoryBase<Factory>), HOLEY_FROZEN_ELEMENTS), FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, SEALED, FactoryBase::<Factory>::internal_sealed_symbol_699b0(factory as *mut FactoryBase<Factory>), HOLEY_SEALED_ELEMENTS), FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, NONE, FactoryBase::<Factory>::internal_nonextensible_symbol_86afb(factory as *mut FactoryBase<Factory>), HOLEY_NONEXTENSIBLE_ELEMENTS)];
        {
            let mut t_1 = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t_1 as *mut UpdateDirectionCheck) = update_direction_check::kFwd;
            *(&raw mut t_1 as *mut UpdateDirectionCheck).add(1) = update_direction_check::kBwd;
            let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const UpdateDirectionCheck, __size_: 2 };
            for direction in rt::each(range_1.begin(), range_1.end()) {
                let mut i: usize = 0;
                while i < rt::len(&raw const configs) {
                    field_type_tracking_unittest_TestMultipleElementsKindTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_UpdateDirectionCheck_68cc4(isolate, (&raw mut configs as *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig).add(i), *direction);
                    i = i.wrapping_add(1);
                }
            }
        }
    }
}

pub static FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_test_info_() {
    *FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac81);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ElementsKindTransitionFromMapNotOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            unique_ptr_ac81::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test,
                >::internal_new_2bdb9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
    pub isolate: *mut Isolate,
    pub attributes: PropertyAttributes,
    pub symbol: Handle<Symbol>,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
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
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        let any_type = FieldType::Any_Isolate_ptr((*this).isolate);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        rt::check!(
            Map::owns_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map->owns_descriptors()"
        );
        Map::CopyWithField(
            (*this).isolate,
            map,
            DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::MakeString_Isolate_ptr(
                (*this).isolate, c"foo".as_ptr()
            )),
            any_type,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            INSERT_TRANSITION,
        )
        .ToHandleChecked();
        rt::check!(
            !Map::owns_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->owns_descriptors()"
        );
        Expectations::SetElementsKind(expectations, (*this).elements_kind);
        Expectations::ChangeAttributesForAllProperties(expectations, (*this).attributes);
        Map::CopyForPreventExtensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle::<Symbol>::internal_new_T_674_f08ef((*this).symbol),
            c"CopyForPreventExtensions".as_ptr(),
            false,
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

pub unsafe fn field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_f6623(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
) {
    let value_type = FieldType::Class_DirectHandle_Map(
        DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
        isolate,
    );
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    // Smi + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // HeapObject + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // Double + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // Smi + Double -> Double

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
}

pub unsafe fn field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_525c3(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig,
) {
    let value_type = FieldType::Class_DirectHandle_Map(
        DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
        isolate,
    );
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    // Smi + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // HeapObject + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // Double + HeapObject -> Tagged

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    // Smi + Double -> Double

    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_vtable {
        destroy: FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config =
            FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(isolate);
        field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_525c3(
            isolate,
            &raw mut config,
        );
    }
}

pub static FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_test_info_() {
    *FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8e8);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeTransitionFromMapOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            unique_ptr_a8e8::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test,
                >::internal_new_06a80());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
    pub isolate_: *mut Isolate,
    pub prototype_: Handle<JSObject>,
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, prototype_: Handle::<JSObject>::new() };
        let factory = Isolate::factory(isolate);
        this.prototype_ = Factory::NewJSObjectFromMap(
            factory,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        rt::local!(update, MapUpdater);
        MapUpdater::ctor(update, (*this).isolate_, map);
        MapUpdater::ApplyPrototypeTransition(
            update,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>((*this).prototype_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_vtable {
        destroy: FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut config =
            FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate);
        field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_f6623(
            isolate,
            &raw mut config,
        );
    }
}

pub static FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_test_info_() {
    *FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcac);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeTransitionFromMapNotOwningDescriptor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            unique_ptr_dcac::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test,
                >::internal_new_4fdba());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
    pub isolate_: *mut Isolate,
    pub prototype_: Handle<JSObject>,
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, prototype_: Handle::<JSObject>::new() };
        let factory = Isolate::factory(isolate);
        this.prototype_ = Factory::NewJSObjectFromMap(
            factory,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0)),
            allocation_type::kYoung,
            MaybeDirectHandle::<AllocationSite>::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle<Map>, expectations: *mut Expectations) -> Handle<Map> {
        let any_type = FieldType::Any_Isolate_ptr((*this).isolate_);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        if Map::owns_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            Map::CopyWithField(
                (*this).isolate_,
                map,
                DirectHandle::<Name>::internal_new_T_674_84c5b::<String_>(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::MakeString_Isolate_ptr(
                    (*this).isolate_, c"foo".as_ptr()
                )),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Smi(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
        }
        rt::check!(
            !Map::owns_descriptors(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map->owns_descriptors()"
        );
        rt::local!(update, MapUpdater);
        MapUpdater::ctor(update, (*this).isolate_, map);
        MapUpdater::ApplyPrototypeTransition(
            update,
            DirectHandle_JSPrototype::internal_new_T_674_84c5b::<JSObject>((*this).prototype_),
        )
    }
}

//
// A set of tests for higher level transitioning mechanics.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataFieldOperator {
    pub constness_: PropertyConstness,
    pub representation_: Representation,
    pub attributes_: PropertyAttributes,
    pub heap_type_: DirectHandle<FieldType>,
    pub value_: DirectHandle<Object>,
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
        Self {
            constness_: constness,
            representation_: representation,
            attributes_: attributes,
            heap_type_: heap_type,
            value_: value,
        }
    }

    #[inline]
    pub unsafe fn DoTransition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::TransitionToDataField(
            expectations,
            map,
            (*this).attributes_,
            (*this).constness_,
            (*this).representation_,
            (*this).heap_type_,
            (*this).value_,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataConstantOperator {
    pub attributes_: PropertyAttributes,
    pub value_: Handle<JSFunction>,
}

impl TransitionToDataConstantOperator {
    #[inline]
    pub unsafe fn new(value: Handle<JSFunction>, attributes: PropertyAttributes) -> Self {
        Self { attributes_: attributes, value_: value }
    }

    #[inline]
    pub unsafe fn DoTransition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::TransitionToDataConstant(
            expectations,
            map,
            (*this).attributes_,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef((*this).value_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToAccessorConstantOperator {
    pub attributes_: PropertyAttributes,
    pub pair_: Handle<AccessorPair>,
}

impl TransitionToAccessorConstantOperator {
    #[inline]
    pub unsafe fn new(pair: Handle<AccessorPair>, attributes: PropertyAttributes) -> Self {
        Self { attributes_: attributes, pair_: pair }
    }

    #[inline]
    pub unsafe fn DoTransition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle<Map>,
    ) -> DirectHandle<Map> {
        Expectations::TransitionToAccessorConstant(
            expectations,
            map,
            (*this).attributes_,
            DirectHandle::<AccessorPair>::internal_new_T_674_f08ef((*this).pair_),
        )
    }
}

/// Checks that field generalization happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldGeneralizationChecker {
    pub descriptor_: i32,
    pub constness_: PropertyConstness,
    pub representation_: Representation,
    pub attributes_: PropertyAttributes,
    pub heap_type_: DirectHandle<FieldType>,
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
        Self {
            descriptor_: descriptor,
            constness_: constness,
            representation_: representation,
            attributes_: attributes,
            heap_type_: heap_type,
        }
    }

    #[inline]
    pub unsafe fn Check(
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        rt::check!(
            !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map2->is_deprecated()"
        );
        rt::check!(
            Map::is_deprecated(map1.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"map1->is_deprecated()"
        );
        let _cmp = base_CmpNEImpl_T_T_425_42c5b::<Map>(
            map1.internal_op_deref_const_6bcd5(),
            map2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 != *map2");
        let updated_map = Map::Update(isolate, map1);
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map2.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map2 == *updated_map");
        CheckMigrationTarget(
            isolate,
            map1.internal_op_deref_const_6bcd5(),
            updated_map.internal_op_deref_const_6bcd5(),
        );
        Expectations::SetDataField_PropertyAttributes(
            expectations,
            (*this).descriptor_,
            (*this).attributes_,
            (*this).constness_,
            (*this).representation_,
            (*this).heap_type_,
        );
        rt::check!(
            Expectations::Check(expectations, map2.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations->Check(*map2)"
        );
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
    pub unsafe fn Check(
        this: *mut Self,
        isolate: *mut Isolate,
        expectations: *mut Expectations,
        map1: DirectHandle<Map>,
        map2: DirectHandle<Map>,
    ) {
        rt::check!(
            !Map::is_deprecated(map2.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!map2->is_deprecated()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            map1.internal_op_deref_const_6bcd5(),
            map2.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*map1 == *map2");
        rt::check!(
            Expectations::Check(expectations, map2.internal_op_deref_const_6bcd5()),
            V8_Fatal,
            c"expectations->Check(*map2)"
        );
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
pub unsafe fn TestTransitionTo_ddb2(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionToAccessorConstantOperator,
    transition_op2: *mut TransitionToAccessorConstantOperator,
    checker: *mut SameMapChecker,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    let mut expectations1 = *expectations;
    let map1 = TransitionToAccessorConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    let mut expectations2 = *expectations;
    let map2 = TransitionToAccessorConstantOperator::DoTransition(transition_op2, &raw mut expectations2, map);
    // Let the test customization do the check.
    SameMapChecker::Check(checker, isolate, &raw mut expectations2, map1, map2);
}

pub unsafe fn TestTransitionTo_405a(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionToDataConstantOperator,
    transition_op2: *mut TransitionToDataConstantOperator,
    checker: *mut SameMapChecker,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    let mut expectations2 = *expectations;
    let map2 = TransitionToDataConstantOperator::DoTransition(transition_op2, &raw mut expectations2, map);
    // Let the test customization do the check.
    SameMapChecker::Check(checker, isolate, &raw mut expectations2, map1, map2);
}

pub unsafe fn TestTransitionTo_35ea(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionToDataConstantOperator,
    transition_op2: *mut TransitionToDataFieldOperator,
    checker: *mut SameMapChecker,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    let mut expectations2 = *expectations;
    let map2 = TransitionToDataFieldOperator::DoTransition(transition_op2, &raw mut expectations2, map);
    // Let the test customization do the check.
    SameMapChecker::Check(checker, isolate, &raw mut expectations2, map1, map2);
}

pub unsafe fn TestTransitionTo_f6b0(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionToDataFieldOperator,
    transition_op2: *mut TransitionToDataFieldOperator,
    checker: *mut FieldGeneralizationChecker,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::local!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle::<Map>::internal_new_T_674_f08ef(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(
        Expectations::Check(expectations, map.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations.Check(*map)"
    );
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataFieldOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(
        Expectations::Check(&raw const expectations1, map1.internal_op_deref_const_6bcd5()),
        V8_Fatal,
        c"expectations1.Check(*map1)"
    );
    let mut expectations2 = *expectations;
    let map2 = TransitionToDataFieldOperator::DoTransition(transition_op2, &raw mut expectations2, map);
    // Let the test customization do the check.
    FieldGeneralizationChecker::Check(checker, isolate, &raw mut expectations2, map1, map2);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataFieldToDataField_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_TransitionDataFieldToDataField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_vtable {
        destroy: FieldTypeTrackingTest_TransitionDataFieldToDataField_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_TransitionDataFieldToDataField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_TransitionDataFieldToDataField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_TransitionDataFieldToDataField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value1 = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            isolate,
        );
        let mut transition_op1 = TransitionToDataFieldOperator::new(
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
            value1,
            NONE,
        );
        let value2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0),
        );
        let mut transition_op2 = TransitionToDataFieldOperator::new(
            property_constness::kMutable,
            Representation::Double(),
            any_type,
            value2,
            NONE,
        );
        let mut checker = FieldGeneralizationChecker::new(
            kPropCount - 1,
            property_constness::kMutable,
            Representation::Double(),
            any_type,
            NONE,
        );
        TestTransitionTo_f6b0(isolate, &raw mut transition_op1, &raw mut transition_op2, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_test_info_() {
    *FieldTypeTrackingTest_TransitionDataFieldToDataField_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5317_15317);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionDataFieldToDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            __Cr_unique_ptr_5317_15317::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_TransitionDataFieldToDataField_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_TransitionDataFieldToDataField_Test,
                >::internal_new_17203());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionDataFieldToDataField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_vtable {
        destroy: FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let js_func = Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        );
        let mut transition_op = TransitionToDataConstantOperator::new(js_func, NONE);
        let mut checker = rt::room!(SameMapChecker);
        TestTransitionTo_405a(isolate, &raw mut transition_op, &raw mut transition_op, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_test_info_() {
    *FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2b2e);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionDataConstantToSameDataConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            unique_ptr_2b2e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test,
                >::internal_new_1aaca());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionDataConstantToSameDataConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_vtable {
        destroy: FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let name = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
        );
        let sloppy_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::CopyInitialMap(
            isolate,
            DirectHandle::<Map>::internal_new_T_674_f08ef(Isolate::function_map(isolate)),
        ));
        let info =
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(Factory::NewSharedFunctionInfoForBuiltin(
                factory,
                MaybeDirectHandle::<String_>::new_T_259::<String_>(name),
                builtin::Illegal,
                0,
                kDontAdapt,
                function_kind::kNormalFunction,
            ));
        rt::check!(
            Map::is_stable(sloppy_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"sloppy_map->is_stable()"
        );
        let js_func1: Handle<JSFunction> = {
            rt::local!(t_1, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_1,
                isolate,
                info,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
            );
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(t_1, sloppy_map))
        };
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let js_func2: Handle<JSFunction> = {
            rt::local!(t_2, Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                t_2,
                isolate,
                info,
                DirectHandle::<Context>::internal_new_T_674_84c5b::<NativeContext>(Isolate::native_context(isolate)),
            );
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(t_2, sloppy_map))
        };
        let mut transition_op2 = TransitionToDataConstantOperator::new(js_func2, NONE);
        let mut checker = rt::room!(SameMapChecker);
        TestTransitionTo_405a(isolate, &raw mut transition_op1, &raw mut transition_op2, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_test_info_() {
    *FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b52);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionDataConstantToAnotherDataConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            unique_ptr_8b52::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test,
                >::internal_new_ad4b6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionDataConstantToAnotherDataConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToDataField_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_TransitionDataConstantToDataField_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_vtable {
        destroy: FieldTypeTrackingTest_TransitionDataConstantToDataField_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_TransitionDataConstantToDataField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_TransitionDataConstantToDataField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_TransitionDataConstantToDataField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let factory = Isolate::factory(isolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let js_func1 = Factory::NewFunctionForTesting(
            factory,
            DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(factory as *mut FactoryBase<Factory>),
            ),
        );
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let value2 = DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::NewHeapNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0),
        );
        let mut transition_op2 = TransitionToDataFieldOperator::new(
            property_constness::kMutable,
            Representation::Tagged(),
            any_type,
            value2,
            NONE,
        );
        let mut checker = rt::room!(SameMapChecker);
        TestTransitionTo_35ea(isolate, &raw mut transition_op1, &raw mut transition_op2, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_test_info_() {
    *FieldTypeTrackingTest_TransitionDataConstantToDataField_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0e7a);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionDataConstantToDataField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            unique_ptr_0e7a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_TransitionDataConstantToDataField_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_TransitionDataConstantToDataField_Test,
                >::internal_new_e03be());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionDataConstantToDataField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_vtable {
        destroy: FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let pair = CreateAccessorPair(isolate, true, true);
        let mut transition_op = TransitionToAccessorConstantOperator::new(pair, NONE);
        let mut checker = rt::room!(SameMapChecker);
        TestTransitionTo_ddb2(isolate, &raw mut transition_op, &raw mut transition_op, &raw mut checker);
    }
}

pub static FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_test_info_() {
    *FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7066);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionAccessorConstantToSameAccessorConstant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            unique_ptr_7066::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test,
                >::internal_new_9622d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

// TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
// TEST(TransitionAccessorConstantToAnotherAccessorConstant)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_HoleyHeapNumber_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_HoleyHeapNumber_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test),
    pub Setup: unsafe fn(*mut FieldTypeTrackingTest_HoleyHeapNumber_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_HoleyHeapNumber_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_HoleyHeapNumber_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_HoleyHeapNumber_Test_vtable {
        destroy: FieldTypeTrackingTest_HoleyHeapNumber_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_HoleyHeapNumber_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_HoleyHeapNumber_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_HoleyHeapNumber_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_HoleyHeapNumber_Test_VTABLE.0.0.slots as *const rt::Table;
        // TODO(ishell): add this test once IS_ACCESSOR_FIELD_SUPPORTED is supported.
        // TEST(TransitionAccessorConstantToAnotherAccessorConstant)
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let mut mhn = FactoryBase::<Factory>::NewHeapNumberFromBits::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            kHoleNanInt64,
        );
        let _cmp = CmpEQImpl_usize_usize(
            kHoleNanInt64,
            HeapNumber::value_as_bits(mhn.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        mhn = FactoryBase::<Factory>::NewHeapNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, 0.0);
        let _cmp = CmpEQImpl_usize_usize(0, HeapNumber::value_as_bits(mhn.internal_op_arrow_const_e867b().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"uint64_t{0} == mhn->value_as_bits()");
        HeapNumber::set_value_as_bits(mhn.internal_op_arrow_const_e867b().op_arrow(), kHoleNanInt64);
        let _cmp = CmpEQImpl_usize_usize(
            kHoleNanInt64,
            HeapNumber::value_as_bits(mhn.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        // Ensure that new storage for uninitialized value or mutable heap number
        // with uninitialized sentinel (kHoleNanInt64) is a mutable heap number
        // with uninitialized sentinel.
        let mut obj =
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_0f9f>(Object::NewStorageFor(
                isolate,
                Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<UninitializedHole>(
                    FactoryBase::<Factory>::internal_uninitialized_value_c9595(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                Representation::Double(),
            ));
        rt::check!(
            IsUninitializedHeapNumber(obj.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"IsUninitializedHeapNumber(*obj)"
        );
        obj = DirectHandle::<Object>::internal_new_T_674_84c5b::<Union_Smi_HeapNumber_0f9f>(Object::NewStorageFor(
            isolate,
            Handle::<Union_Smi_HeapNumber_0f9f>::new_T_172::<HeapNumber>(mhn),
            Representation::Double(),
        ));
        rt::check!(IsHeapNumber(obj.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsHeapNumber(*obj)");
        let _cmp = CmpEQImpl_usize_usize(
            kHoleNanInt64,
            HeapNumber::value_as_bits(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<HeapNumber>(
                    obj.internal_op_deref_const_1a7e3(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"kHoleNanInt64 == Cast<HeapNumber>(*obj)->value_as_bits()");
    }
}

pub static FieldTypeTrackingTest_HoleyHeapNumber_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_HoleyHeapNumber_Test_test_info_() {
    *FieldTypeTrackingTest_HoleyHeapNumber_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3224);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HoleyHeapNumber".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            unique_ptr_3224::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_HoleyHeapNumber_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_HoleyHeapNumber_Test>::internal_new_ce5a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_HoleyHeapNumber_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_vtable {
        destroy: FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allow_natives_syntax, FlagScope<bool>);
        FlagScope::<bool>::ctor_FlagValue_bool_ptr(
            allow_natives_syntax,
            &raw mut (*v8_flags.p()).allow_natives_syntax,
            true,
        );
        let _allow_natives_syntax = rt::guard(allow_natives_syntax);
        let store_func_source: *const i8 = c"function store(o, v) {  %SetNamedProperty(o, 'v', v);}".as_ptr();
        FieldTypeTrackingTest::TestStoreToConstantField_PlusMinusZero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::TestStoreToConstantField_NaN(this as *mut FieldTypeTrackingTest, store_func_source, 1);
    }
}

pub static FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_test_info_() {
    *FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e00);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreToConstantField_PlusMinusZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            unique_ptr_2e00::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test,
                >::internal_new_c0075());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_StoreToConstantField_PlusMinusZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_vtable {
        destroy: FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  Object.defineProperty(o, 'v',                         {value: v,                          writable: true,                          configurable: true,                          enumerable: true});}".as_ptr();
        FieldTypeTrackingTest::TestStoreToConstantField_PlusMinusZero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::TestStoreToConstantField_NaN(this as *mut FieldTypeTrackingTest, store_func_source, 1);
    }
}

pub static FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_test_info_() {
    *FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c341_7c341);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreToConstantField_ObjectDefineProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            __Cr_unique_ptr_c341_7c341::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test,
                >::internal_new_8a823());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_StoreToConstantField_ObjectDefineProperty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_vtable {
        destroy: FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  Reflect.set(o, 'v', v);}".as_ptr();
        FieldTypeTrackingTest::TestStoreToConstantField_PlusMinusZero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::TestStoreToConstantField_NaN(this as *mut FieldTypeTrackingTest, store_func_source, 1);
    }
}

pub static FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_test_info_() {
    *FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5561_25561);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreToConstantField_ReflectSet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            __Cr_unique_ptr_5561_25561::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test,
                >::internal_new_2bf4e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_StoreToConstantField_ReflectSet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_vtable {
        destroy: FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let store_func_source: *const i8 = c"function store(o, v) {  o.v = v;}".as_ptr();
        FieldTypeTrackingTest::TestStoreToConstantField_PlusMinusZero(
            this as *mut FieldTypeTrackingTest,
            store_func_source,
            1,
        );
        FieldTypeTrackingTest::TestStoreToConstantField_NaN(this as *mut FieldTypeTrackingTest, store_func_source, 1);
    }
}

pub static FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_test_info_() {
    *FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4bf5);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StoreToConstantField_StoreIC".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            unique_ptr_4bf5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test>::internal_new_f7a42(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_StoreToConstantField_StoreIC_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_NormalizeToMigrationTarget_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_NormalizeToMigrationTarget_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_vtable {
        destroy: FieldTypeTrackingTest_NormalizeToMigrationTarget_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_NormalizeToMigrationTarget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_NormalizeToMigrationTarget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_NormalizeToMigrationTarget_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::check!(
            IsNormalizedMapCache(Context::normalized_map_cache(
                Isolate::native_context(isolate).internal_op_arrow_const_e867b().op_arrow() as *const Context
            )),
            V8_Fatal,
            c"IsNormalizedMapCache(isolate->native_context()->normalized_map_cache())"
        );
        let base_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Create(isolate, 4));
        let existing_normalized_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Normalize(
            isolate,
            base_map,
            CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_ExistingMap".as_ptr(),
        ));
        Map::set_is_migration_target(
            existing_normalized_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            true,
        );
        // Normalizing a second map should hit the normalized map cache, including it
        // being OK for the new map to be a migration target.
        rt::check!(
            !Map::is_migration_target(base_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"!base_map->is_migration_target()"
        );
        let new_normalized_map = DirectHandle::<Map>::internal_new_T_674_f08ef(Map::Normalize(
            isolate,
            base_map,
            CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_NewMap".as_ptr(),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_f628d::<Map, Map>(
            existing_normalized_map.internal_op_deref_const_6bcd5(),
            new_normalized_map.internal_op_deref_const_6bcd5(),
        );
        rt::check!(_cmp, V8_Fatal, c"*existing_normalized_map == *new_normalized_map");
        rt::check!(
            Map::is_migration_target(new_normalized_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"new_normalized_map->is_migration_target()"
        );
    }
}

pub static FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_test_info_() {
    *FieldTypeTrackingTest_NormalizeToMigrationTarget_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_647e);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NormalizeToMigrationTarget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            unique_ptr_647e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FieldTypeTrackingTest_NormalizeToMigrationTarget_Test>>(
                    TestFactoryImpl::<FieldTypeTrackingTest_NormalizeToMigrationTarget_Test>::internal_new_72946(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_NormalizeToMigrationTarget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_vtable {
        destroy: FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for from in rt::values_in(FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_TestBody_reps.p()) {
            let most_generic_rep = from.MostGenericInPlaceChange();
            rt::check!(
                from.CanBeInPlaceChangedTo(most_generic_rep),
                V8_Fatal,
                c"from.CanBeInPlaceChangedTo(most_generic_rep)"
            );
            let mut might_be_deprecated = false;
            for to in rt::values_in(FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_TestBody_reps.p()) {
                // Skip representation narrowing cases.
                if !Representation::fits_into(&raw const from, to) {
                    continue;
                }
                if !from.CanBeInPlaceChangedTo(to) {
                    might_be_deprecated = true;
                }
            }
            let _cmp = CmpEQImpl_bool_bool(from.MightCauseMapDeprecation(), might_be_deprecated);
            rt::check!(_cmp, V8_Fatal, c"from.MightCauseMapDeprecation() == might_be_deprecated");
        }
    }
}

pub static FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_test_info_() {
    *FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6226);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RepresentationPredicatesAreInSync".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            unique_ptr_6226::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test,
                >::internal_new_48e8e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

pub static FieldTypeTrackingTest_RepresentationPredicatesAreInSync_Test_TestBody_reps: rt::Global<[Representation; 6]> =
    rt::Global::new([
        Representation { kind_: 0 },
        Representation { kind_: 1 },
        Representation { kind_: 2 },
        Representation { kind_: 3 },
        Representation { kind_: 4 },
        Representation { kind_: 5 },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test {
    pub base: FieldTypeTrackingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_vtable {
    pub destroy: unsafe fn(*mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test),
    pub delete: unsafe fn(*mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test),
    pub SetUp: unsafe fn(*mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test),
    pub TearDown: unsafe fn(*mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test),
    pub TestBody: unsafe fn(*mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test),
    pub Setup: unsafe fn(
        *mut FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_VTABLE: rt::Const<(
    rt::VTable<FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_vtable {
        destroy: FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test::dtor,
        delete: |p0| unsafe {
            FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        FieldTypeTrackingTest::ctor(this as *mut FieldTypeTrackingTest);
        *(this as *mut *const rt::Table) =
            &raw const FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let factory = Isolate::factory(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let smi_value = DirectHandle::<Smi>::internal_new_T_674_f08ef(Factory::last_script_id(factory));
        let double_value = DirectHandle::<HeapNumber>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_nan_value_cf2f3(factory as *mut FactoryBase<Factory>),
        );
        let heapobject_value = DirectHandle::<OrderedHashMap>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_empty_ordered_hash_map_51a6d(factory as *mut FactoryBase<Factory>),
        );
        let rep_smi = Representation::Smi();
        let rep_double = Representation::Double();
        let rep_heapobject = Representation::HeapObject();
        let rep_tagged = Representation::Tagged();
        // Verify the behavior of Object::FitsRepresentation() with and
        // without coercion. A Smi can be "coerced" into a Double
        // representation by converting it to a HeapNumber. If coercion is
        // disallowed, that query should fail.
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_smi,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == Object::FitsRepresentation(*smi_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_smi,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_double,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_double, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_double,
                false,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_double, false) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == Object::FitsRepresentation(*smi_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_heapobject,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == Object::FitsRepresentation(*smi_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.internal_op_deref_const_d0b72().base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == Object::FitsRepresentation(*double_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == Object::FitsRepresentation(*double_value, rep_double, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == Object::FitsRepresentation(*double_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == Object::FitsRepresentation(*double_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == Object::FitsRepresentation(*heapobject_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_smi,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == Object::FitsRepresentation(*heapobject_value, rep_double, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_double,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == Object::FitsRepresentation(*heapobject_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == Object::FitsRepresentation(*heapobject_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.internal_op_deref_const_6bcd5().base.base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == true");
    }
}

pub static FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_test_info_() {
    *FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80b0);
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckFitsRepresentationPredicate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            SuiteApiResolver::<FieldTypeTrackingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            unique_ptr_80b0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test>,
                >(TestFactoryImpl::<
                    FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test,
                >::internal_new_81631());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}
