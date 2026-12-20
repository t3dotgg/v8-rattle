// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/field-type-tracking-unittest.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_i32, CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, CmpNEImpl_usize_usize, V8_Fatal,
};
use crate::src::base::macros::{bit_cast_f64_usize, bit_cast_usize_f64};
use crate::src::base::vector::base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::common::globals::{
    allocation_type, concurrency_mode, kDontAdapt, kHoleNanInt64, new_js_object_type, store_origin,
};
use crate::src::copies::base::flags::Flags_DependencyGroup_u32;
use crate::src::copies::base::logging::{
    CmpEQImpl_0fd6, CmpEQImpl_ElementsKind_ElementsKind, CmpEQImpl_PropertyKind_PropertyKind,
    CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref, CmpNEImpl_i32_i32,
};
use crate::src::copies::lib::span::span_DirectHandle_Map;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::{
    DirectHandle_AccessorPair, DirectHandle_Code, DirectHandle_Context, DirectHandle_FieldType,
    DirectHandle_HeapNumber, DirectHandle_JSAny, DirectHandle_JSFunction, DirectHandle_JSObject,
    DirectHandle_JSPrototype, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_OrderedHashMap,
    DirectHandle_SharedFunctionInfo, DirectHandle_Smi, DirectHandle_String_, DirectHandle_Symbol, Handle_7125,
    Handle_AccessorPair, Handle_Code, Handle_JSFunction, Handle_JSObject, Handle_Map, Handle_Object, Handle_Symbol,
    Handle_fe3d,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_AllocationSite, MaybeDirectHandle_Map, MaybeDirectHandle_Object, MaybeDirectHandle_String_,
    kNullMaybeHandle,
};
use crate::src::heap::factory::{Factory, Factory_CodeBuilder, Factory_JSFunctionBuilder};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_AccessorPair_Object_Tagged, Cast_FieldType_Object_Tagged, Cast_HeapNumber_Object_Tagged,
    Cast_JSObject_Object_DirectHandle, Cast_Map_Object_Tagged,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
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
use crate::src::objects::instance_type::JS_ARRAY_TYPE;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::{IsNormalizedMapCache, Map};
use crate::src::objects::map_updater::MapUpdater;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{
    Brief, CLEAR_INOBJECT_PROPERTIES, INSERT_TRANSITION, Object, UPDATE_WRITE_BARRIER, op_shl,
};
use crate::src::objects::oddball_predicates::{IsUndefined, IsUndefined_Tagged_HeapObject, IsUninitializedHole};
use crate::src::objects::property::{Descriptor, op_shl_PropertyAttributes_ref};
use crate::src::objects::property_details::{
    FROZEN, IsGeneralizableTo_PropertyConstness, NONE, PropertyAttributes, PropertyConstness, PropertyKind,
    PropertyLocation, READ_ONLY, Representation, SEALED, property_constness, property_kind, property_location,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged_DescriptorArray, Tagged_Map, Tagged_Name, Tagged_Object};
use crate::src::objects::transitions::TransitionsAccessor;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::common::flag_utils::FlagScope_bool;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_1abb_712_f1abb, __Cr_make_unique_6ec9_712_96ec9, __Cr_make_unique_d072_712_fd072,
    __Cr_unique_ptr_0820_b0820, __Cr_unique_ptr_5317_15317, __Cr_unique_ptr_53c6_a53c6, __Cr_unique_ptr_5561_25561,
    __Cr_unique_ptr_7972_ac5accce738d7972, __Cr_unique_ptr_8fa4_28fa4, __Cr_unique_ptr_c341_7c341, make_unique_022a,
    make_unique_0241, make_unique_0822, make_unique_0999, make_unique_0d8b, make_unique_0eac, make_unique_12ef,
    make_unique_1668, make_unique_287b, make_unique_293d, make_unique_32b5, make_unique_380f, make_unique_4679,
    make_unique_4e10, make_unique_5505, make_unique_5566, make_unique_5ccc, make_unique_5f40, make_unique_64c4,
    make_unique_65d1, make_unique_66e9, make_unique_7299, make_unique_78b7, make_unique_8c18, make_unique_9053,
    make_unique_9b2a, make_unique_a1a0, make_unique_abe4, make_unique_b0e5, make_unique_b9c6, make_unique_bfd9,
    make_unique_c425, make_unique_cbdb, make_unique_d6a4, make_unique_da83, make_unique_e11e, make_unique_e35e,
    make_unique_e712, make_unique_e89e, make_unique_e9ba, make_unique_efcb, make_unique_fc39, make_unique_ffae,
    unique_ptr_0e7a, unique_ptr_19d1, unique_ptr_2895, unique_ptr_2b2e, unique_ptr_2e00, unique_ptr_3224,
    unique_ptr_32f4, unique_ptr_4bf5, unique_ptr_5186, unique_ptr_539c, unique_ptr_5639, unique_ptr_5f05,
    unique_ptr_6226, unique_ptr_638d, unique_ptr_63e9, unique_ptr_647e, unique_ptr_6998, unique_ptr_6d6e,
    unique_ptr_7066, unique_ptr_70bc, unique_ptr_7cb6, unique_ptr_80b0, unique_ptr_8b52, unique_ptr_9f71,
    unique_ptr_a441, unique_ptr_a5c7, unique_ptr_a8e8, unique_ptr_ac81, unique_ptr_b026, unique_ptr_b328,
    unique_ptr_bf09, unique_ptr_cf07, unique_ptr_dcac, unique_ptr_e6f7, unique_ptr_ea6b, unique_ptr_eae8,
    unique_ptr_f70a, unique_ptr_fad8, unique_ptr_fb61,
};
use crate::test_::unittests::copies::lib::array::array_DirectHandle_Map_7;
use crate::test_::unittests::copies::lib::initializer_list::initializer_list_UpdateDirectionCheck;
use crate::test_::unittests::copies::src::base::logging::{
    CmpEQImpl_acbd, CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref, CmpNEImpl_f64_f64,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_FieldTypeTrackingTest, SuiteApiResolver_FieldTypeTrackingTest,
};
use crate::test_::unittests::test_utils::{MakeName, TestWithNativeContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// TODO(ishell): fix this once TransitionToAccessorProperty is able to always
// keep map in fast mode.
pub const IS_ACCESSOR_FIELD_SUPPORTED: bool = false;

// Number of properties used in the tests.
pub const kPropCount: i32 = 7;

pub type ChangeAlertMechanism = u32;
pub const kDeprecation: ChangeAlertMechanism = 0;
pub const kFieldOwnerDependency: ChangeAlertMechanism = 1;
pub const kNoAlert: ChangeAlertMechanism = 2;

pub unsafe fn CreateAccessorPair(isolate: *mut Isolate, with_getter: bool, with_setter: bool) -> Handle_AccessorPair {
    let factory = Isolate::factory(isolate);
    let pair = FactoryBase_Factory::NewAccessorPair(factory as *mut FactoryBase_Factory);
    let empty_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
        factory as *mut FactoryBase_Factory,
    ));
    if with_getter {
        let func = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(factory, empty_string));
        AccessorPair::set_getter(
            pair.op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    if with_setter {
        let func = DirectHandle_JSFunction::new_JSFunction(Factory::NewFunctionForTesting(factory, empty_string));
        AccessorPair::set_setter(
            pair.op_arrow().op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(func.op_deref().base.base),
            UPDATE_WRITE_BARRIER,
        );
    }
    pair
}

// Check cached migration target map after Map::Update() and Map::TryUpdate()
pub unsafe fn CheckMigrationTarget(isolate: *mut Isolate, old_map: Tagged_Map, new_map: Tagged_Map) {
    let target = TransitionsAccessor::GetMigrationTarget(&mut TransitionsAccessor::new(isolate, old_map, false));
    if target.base.is_null() {
        return;
    }
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map, target);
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
    pub kinds_: [PropertyKind; 10],
    pub locations_: [PropertyLocation; 10],
    pub constnesses_: [PropertyConstness; 10],
    pub attributes_: [PropertyAttributes; 10],
    pub representations_: [Representation; 10],
    // FieldType for kField, value for DATA_CONSTANT and getter for
    // ACCESSOR_CONSTANT.
    pub values_: [DirectHandle_Object; 10],
    // Setter for ACCESSOR_CONSTANT.
    pub setter_values_: [DirectHandle_Object; 10],
    pub number_of_properties_: i32,
}

impl Expectations {
    pub const MAX_PROPERTIES: i32 = 10;

    #[inline]
    pub unsafe fn ctor_ElementsKind(this: *mut Self, isolate: *mut Isolate, elements_kind: ElementsKind) {
        (*this).isolate_ = isolate;
        (*this).elements_kind_ = elements_kind;
        rt::construct_array(&raw mut (*this).representations_ as *mut Representation, 10usize, |e_1| {
            *e_1 = Representation::new()
        });
        rt::construct_array(&raw mut (*this).values_ as *mut DirectHandle_Object, 10usize, |e_2| {
            *e_2 = DirectHandle_Object::new()
        });
        rt::construct_array(&raw mut (*this).setter_values_ as *mut DirectHandle_Object, 10usize, |e_3| {
            *e_3 = DirectHandle_Object::new()
        });
        (*this).number_of_properties_ = 0;
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        Self::ctor_ElementsKind(
            this,
            isolate,
            Map::elements_kind(
                JSFunction::initial_map(Isolate::object_function(isolate).op_arrow().op_arrow()).op_arrow(),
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
        mut value: DirectHandle_Object,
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
            value = DirectHandle_Object::new_FieldType(FieldType::Any_Isolate_ptr((*this).isolate_));
            representation = Representation::Tagged();
        }
        *(&raw mut (*this).constnesses_ as *mut PropertyConstness).offset(index as isize) = constness;
        *(&raw mut (*this).attributes_ as *mut PropertyAttributes).offset(index as isize) = attributes;
        *(&raw mut (*this).representations_ as *mut Representation).offset(index as isize) = representation;
        *(&raw mut (*this).values_ as *mut DirectHandle_Object).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn Print(this: *const Self) {
        rt::large!(os, StdoutStream);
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
                        (*(&raw const (*this).values_ as *const DirectHandle_Object).offset(i as isize)).op_deref(),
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
                                &Brief::new_1(
                                    (*(&raw const (*this).values_ as *const DirectHandle_Object).offset(i as isize))
                                        .op_deref()
                                        .base,
                                ),
                            ),
                            c", set: ".as_ptr(),
                        ),
                        &Brief::new_1(
                            (*(&raw const (*this).setter_values_ as *const DirectHandle_Object).offset(i as isize))
                                .op_deref()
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
        field_type: DirectHandle_FieldType,
    ) {
        Self::Init(
            this,
            index,
            property_kind::kData,
            attrs,
            constness,
            property_location::kField,
            representation,
            DirectHandle_Object::new_FieldType(field_type),
        );
    }

    #[inline]
    pub unsafe fn SetDataField(
        this: *mut Self,
        index: i32,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle_FieldType,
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
            DirectHandle_Object::new_FieldType(FieldType::Any_Isolate_ptr((*this).isolate_)),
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
        value: DirectHandle_JSFunction,
    ) {
        let field_type = DirectHandle_FieldType::new_Tagged_FieldType(
            FieldType::Class(HeapObject::map(&raw const (*value.op_arrow().op_arrow().op_arrow()).base.base.base.base)),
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
            DirectHandle_Object::new_FieldType(field_type),
        );
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_i32_PropertyAttributes_DirectHandle_Object_Dire(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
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
        *(&raw mut (*this).setter_values_ as *mut DirectHandle_Object).offset(index as isize) = setter;
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
        this: *mut Self,
        index: i32,
        attrs: PropertyAttributes,
        pair: DirectHandle_AccessorPair,
    ) {
        let getter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_Object_Dire(this, index, attrs, getter, setter);
    }

    #[inline]
    pub unsafe fn SetAccessorConstant_DirectHandle_Object(
        this: *mut Self,
        index: i32,
        getter: DirectHandle_Object,
        setter: DirectHandle_Object,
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
    pub unsafe fn SetAccessorConstant(this: *mut Self, index: i32, pair: DirectHandle_AccessorPair) {
        let getter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        Self::SetAccessorConstant_DirectHandle_Object(this, index, getter, setter);
    }

    #[inline]
    pub unsafe fn Check_Tagged_DescriptorArray(
        this: *const Self,
        descriptors: Tagged_DescriptorArray,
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
        if details.attributes() as i32 != expected_attributes as i32 {
            return false;
        }
        let expected_representation =
            *(&raw const (*this).representations_ as *const Representation).offset(descriptor.as_int() as isize);
        if !details.representation().Equals(expected_representation) {
            return false;
        }
        let expected_value: Tagged_Object = (*(&raw const (*this).values_ as *const DirectHandle_Object)
            .offset(descriptor.as_int() as isize))
        .op_deref();
        if details.location() == property_location::kField {
            if details.kind() == property_kind::kData {
                let type_ = DescriptorArray::GetFieldType(descriptors.op_arrow(), descriptor);
                Cast_FieldType_Object_Tagged(expected_value, SourceLocation::CurrentIfDebug())
                    .base
                    .base
                    .op_eq_1_usize(type_.base.base)
            } else {
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        } else {
            let _cmp = CmpEQImpl_PropertyKind_PropertyKind(property_kind::kAccessor, details.kind());
            rt::check!(_cmp, V8_Fatal, c"PropertyKind::kAccessor == details.kind()");
            let value = DescriptorArray::GetStrongValue(descriptors.op_arrow(), descriptor);
            if value.base.op_eq_1_usize(expected_value.base) {
                return true;
            }
            if !IsAccessorPair(value) {
                return false;
            }
            let pair = Cast_AccessorPair_Object_Tagged(value, SourceLocation::CurrentIfDebug());
            AccessorPair::Equals(
                pair.op_arrow(),
                expected_value,
                (*(&raw const (*this).setter_values_ as *const DirectHandle_Object)
                    .offset(descriptor.as_int() as isize))
                .op_deref(),
            )
        }
    }

    #[inline]
    pub unsafe fn Check_i32(this: *const Self, map: Tagged_Map, expected_nof: i32) -> bool {
        let _cmp = CmpEQImpl_ElementsKind_ElementsKind((*this).elements_kind_, Map::elements_kind(map.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"elements_kind_ == map->elements_kind()");
        rt::check!(
            (*this).number_of_properties_ <= Self::MAX_PROPERTIES,
            V8_Fatal,
            c"number_of_properties_ <= MAX_PROPERTIES"
        );
        let _cmp = CmpEQImpl_i32_i32(expected_nof, Map::NumberOfOwnDescriptors(map.op_arrow()));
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
    pub unsafe fn Check(this: *const Self, map: Tagged_Map) -> bool {
        Self::Check_i32(this, map, (*this).number_of_properties_)
    }

    #[inline]
    pub unsafe fn CheckNormalized(this: *const Self, map: Tagged_Map) -> bool {
        rt::check!(Map::is_dictionary_map(map.op_arrow()), V8_Fatal, c"map->is_dictionary_map()");
        let _cmp = CmpEQImpl_ElementsKind_ElementsKind((*this).elements_kind_, Map::elements_kind(map.op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"elements_kind_ == map->elements_kind()");
        // TODO(leszeks): Iterate over the key/value pairs of the map and compare
        // them against the expected fields.
        true
    }

    #[inline]
    pub unsafe fn AsElementsKind(this: *mut Self, mut map: Handle_Map, elements_kind: ElementsKind) -> Handle_Map {
        (*this).elements_kind_ = elements_kind;
        map = Map::AsElementsKind((*this).isolate_, DirectHandle_Map::new_Map(map), elements_kind);
        let _cmp =
            CmpEQImpl_ElementsKind_ElementsKind((*this).elements_kind_, Map::elements_kind(map.op_arrow().op_arrow()));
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
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        field_type: DirectHandle_FieldType,
    ) -> Handle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, field_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::CopyWithField(
            (*this).isolate_,
            map,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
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
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        value: DirectHandle_JSFunction,
    ) -> DirectHandle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataConstant(this, property_index, attributes, value);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        DirectHandle_Map::new_Map(
            Map::CopyWithConstant(
                (*this).isolate_,
                map,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
                DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(value),
                attributes,
                INSERT_TRANSITION,
            )
            .ToHandleChecked(),
        )
    }

    #[inline]
    pub unsafe fn TransitionToDataField(
        this: *mut Self,
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle_FieldType,
        value: DirectHandle_Object,
    ) -> DirectHandle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, heap_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::TransitionToDataProperty(
            (*this).isolate_,
            map,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            value,
            attributes,
            constness,
            store_origin::kNamed,
        )
    }

    #[inline]
    pub unsafe fn TransitionToDataConstant(
        this: *mut Self,
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        value: DirectHandle_JSFunction,
    ) -> DirectHandle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataConstant(this, property_index, attributes, value);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        Map::TransitionToDataProperty(
            (*this).isolate_,
            map,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(value),
            attributes,
            property_constness::kConst,
            store_origin::kNamed,
        )
    }

    #[inline]
    pub unsafe fn FollowDataTransition(
        this: *mut Self,
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle_FieldType,
    ) -> DirectHandle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetDataField_PropertyAttributes(this, property_index, attributes, constness, representation, heap_type);
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let target = MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(TransitionsAccessor::SearchTransition_Isolate_ptr(
            (*this).isolate_,
            map,
            Tagged_Name::new_String_(name.op_deref()),
            property_kind::kData,
            attributes,
        ));
        rt::check!(!target.is_null(), V8_Fatal, c"!target.is_null()");
        target.ToHandleChecked()
    }

    #[inline]
    pub unsafe fn AddAccessorConstant(
        this: *mut Self,
        map: DirectHandle_Map,
        attributes: PropertyAttributes,
        pair: DirectHandle_AccessorPair,
    ) -> Handle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
            this,
            property_index,
            attributes,
            pair,
        );
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let mut d = Descriptor::AccessorConstant(
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            DirectHandle_Object::new_AccessorPair(pair),
            attributes,
        );
        Map::CopyInsertDescriptor((*this).isolate_, map, &raw mut d, INSERT_TRANSITION)
    }

    #[inline]
    pub unsafe fn TransitionToAccessorConstant(
        this: *mut Self,
        mut map: DirectHandle_Map,
        attributes: PropertyAttributes,
        pair: DirectHandle_AccessorPair,
    ) -> DirectHandle_Map {
        let _cmp = CmpEQImpl_i32_i32(
            (*this).number_of_properties_,
            Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"number_of_properties_ == map->NumberOfOwnDescriptors()");
        let property_index: i32 = (*this).number_of_properties_;
        (*this).number_of_properties_ = property_index.wrapping_add(1);
        Self::SetAccessorConstant_i32_PropertyAttributes_DirectHandle_AccessorPai(
            this,
            property_index,
            attributes,
            pair,
        );
        let name = MakeName((*this).isolate_, c"prop".as_ptr(), property_index);
        let getter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::getter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let setter = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            AccessorPair::setter(pair.op_arrow().op_arrow().op_arrow()),
            (*this).isolate_,
        );
        let descriptor = DescriptorArray::SearchWithCache(
            Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
            (*this).isolate_,
            Tagged_Name::new_String_(name.op_deref()),
            map.op_deref(),
        );
        map = Map::TransitionToAccessorProperty(
            (*this).isolate_,
            map,
            DirectHandle_Name::new_String__DirectHandle_String_(name),
            descriptor,
            getter,
            setter,
            attributes,
        );
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()),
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
        TestWithNativeContext::ctor(this as *mut TestWithNativeContext);
        *(this as *mut *const rt::Table) = &raw const FieldTypeTrackingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithNativeContext::dtor(this as *mut TestWithNativeContext); }

    #[inline]
    pub unsafe fn Call_Handle_JSObject_Handle_Object(
        this: *mut Self,
        function: DirectHandle_JSFunction,
        args: Handle_JSObject,
        args_3: Handle_Object,
    ) -> MaybeDirectHandle_Object {
        let mut arguments: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_JSObject(args), DirectHandle_Object::new_Object(args_3)];
        MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Execution::Call(
            v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            DirectHandle_Object::new_JSFunction_DirectHandle_JSFunction(function),
            DirectHandle_Object::new_Undefined(FactoryBase_Factory::undefined_value(Isolate::factory(
                v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate),
            )
                as *mut FactoryBase_Factory)),
            base_VectorOf_DirectHandle_Object_array_ref_DirectHandle_Object_array_ref_256_16f7b(&raw mut arguments)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        ))
    }

    #[inline]
    pub unsafe fn TestStoreToConstantField(
        this: *mut Self,
        store_func_source: *const i8,
        value1: Handle_Object,
        value2: Handle_Object,
        expected_rep: Representation,
        expected_constness: PropertyConstness,
        store_repetitions: i32,
    ) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, store_func_source);
        let store_func = v8_TestWithIsolate::GetGlobal_JSFunction_Isolate_ptr(isolate, c"store".as_ptr());
        let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 4));
        // Store value1 to obj1 and check that it got property with expected
        // representation and constness.
        let obj1 = Factory::NewJSObjectFromMap(
            Isolate::factory(isolate),
            initial_map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        for _ in 0..store_repetitions {
            Self::Call_Handle_JSObject_Handle_Object(this, store_func, obj1, value1).Check();
        }
        let map = DirectHandle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(&raw const (*obj1.op_arrow().op_arrow()).base.base),
            isolate,
        );
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpEQImpl_i32_i32(1, Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = CmpEQImpl_0fd6(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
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
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        Self::Call_Handle_JSObject_Handle_Object(this, store_func, obj2, value2).Check();
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map.op_deref(),
            HeapObject::map(&raw const (*obj2.op_arrow().op_arrow()).base.base),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == obj2->map()");
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpEQImpl_i32_i32(1, Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = CmpEQImpl_0fd6(
            property_constness::kConst,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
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
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(
            map.op_deref(),
            HeapObject::map(&raw const (*obj1.op_arrow().op_arrow()).base.base),
        );
        rt::check!(_cmp, V8_Fatal, c"*map == obj1->map()");
        rt::check!(
            !Map::is_dictionary_map(map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!map->is_dictionary_map()"
        );
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpEQImpl_i32_i32(1, Map::NumberOfOwnDescriptors(map.op_arrow().op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"1 == map->NumberOfOwnDescriptors()");
        rt::check!(
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
                first
            )
            .representation()
            .Equals(expected_rep),
            V8_Fatal,
            c"map->instance_descriptors()->GetDetails(first).representation().Equals( expected_rep)"
        );
        let _cmp = CmpEQImpl_0fd6(
            expected_constness,
            DescriptorArray::GetDetails(
                Map::instance_descriptors(map.op_arrow().op_arrow().op_arrow()).op_arrow(),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, store_func_source);
        let minus_zero = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            -0.0,
        ));
        let plus_zero = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            0.0,
        ));
        // +0 and -0 are treated as not equal upon stores.
        let kExpectedFieldConstness: PropertyConstness = property_constness::kMutable;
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, store_func_source);
        let nan_bits: usize = 0x7FF8000000000001;
        let nan_double1 = bit_cast_f64_usize(&raw const nan_bits);
        let nan_double2 = bit_cast_f64_usize(&(nan_bits | 0x12300));
        rt::check!(isnan_f64(nan_double1), V8_Fatal, c"std::isnan(nan_double1)");
        rt::check!(isnan_f64(nan_double2), V8_Fatal, c"std::isnan(nan_double2)");
        let _cmp = CmpNEImpl_f64_f64(nan_double1, nan_double2);
        rt::check!(_cmp, V8_Fatal, c"nan_double1 != nan_double2");
        let _cmp = CmpNEImpl_usize_usize(
            bit_cast_usize_f64(&raw const nan_double1),
            bit_cast_usize_f64(&raw const nan_double2),
        );
        rt::check!(_cmp, V8_Fatal, c"base::bit_cast<uint64_t>(nan_double1) != base::bit_cast<uint64_t>(nan_double2)");
        let nan1 = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            nan_double1,
        ));
        let nan2 = Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            nan_double2,
        ));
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

pub unsafe fn ReconfigureProperty(
    isolate: *mut Isolate,
    map: DirectHandle_Map,
    modify_index: InternalIndex,
    new_kind: PropertyKind,
    new_attributes: PropertyAttributes,
    new_representation: Representation,
    new_field_type: DirectHandle_FieldType,
) -> Handle_Map {
    rt::large!(mu, MapUpdater);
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let pair = DirectHandle_AccessorPair::new_AccessorPair(CreateAccessorPair(isolate, true, true));
        rt::large!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut map = initial_map;
        map = DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(expectations, map, NONE, pair));
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
        rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
        let first = InternalIndex::new(0);
        let new_map = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map,
            first,
            property_kind::kData,
            NONE,
            Representation::None_(),
            none_type,
        ));
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        rt::check!(!Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_stable()");
        rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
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
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(Map::is_stable(new_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"new_map->is_stable()");
        rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
        let new_map2 = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map,
            first,
            property_kind::kData,
            NONE,
            Representation::None_(),
            none_type,
        ));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), new_map2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*new_map == *new_map2");
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            isolate,
        );
        let prepared_map = Map::PrepareForDataProperty(isolate, new_map, first, property_constness::kConst, value);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), prepared_map.op_deref());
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
            Map::is_stable(prepared_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"prepared_map->is_stable()"
        );
        rt::check!(
            Expectations::Check(expectations, prepared_map.op_deref()),
            V8_Fatal,
            c"expectations.Check(*prepared_map)"
        );
        // Now create an object with |map|, migrate it to |prepared_map| and ensure
        // that the data property is uninitialized.
        let factory = Isolate::factory(isolate);
        let obj = DirectHandle_JSObject::new_JSObject(Factory::NewJSObjectFromMap(
            factory,
            map,
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        ));
        JSObject::MigrateToMap(isolate, obj, prepared_map, 0);
        let index = FieldIndex::ForDescriptor(prepared_map.op_deref(), first);
        rt::check!(
            IsUninitializedHole(JSObject::RawFastPropertyAt(obj.op_arrow().op_arrow().op_arrow(), index).base),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    605,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                605,
            ),
            unique_ptr_5186::release({
                *t_4.p() = make_unique_022a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        TestWithNativeContext::RunJS_Object(this as *mut TestWithNativeContext, c"function getter() { return 1; };function setter() {};var o = {};Object.defineProperty(o, 'foo',                       { get: getter, set: setter,                         configurable: true, enumerable: true});".as_ptr());
        let foo_str = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"foo".as_ptr(), __size_: 3 },
        ));
        let obj_name = DirectHandle_String_::new_String_(Factory::InternalizeUtf8String(
            factory,
            string_view { __data_: c"o".as_ptr(), __size_: 1 },
        ));
        let obj_value = DirectHandle_Object::new_Object(
            Object::GetProperty_Isolate_ptr(
                isolate,
                DirectHandle_JSAny::new_JSGlobalObject(Isolate::global_object(isolate)),
                DirectHandle_Name::new_String__DirectHandle_String_(obj_name),
            )
            .ToHandleChecked(),
        );
        rt::check!(IsJSObject(obj_value.op_deref()), V8_Fatal, c"IsJSObject(*obj_value)");
        let obj = Cast_JSObject_Object_DirectHandle(obj_value, SourceLocation::CurrentIfDebug());
        let _cmp = CmpEQImpl_i32_i32(
            1,
            Map::NumberOfOwnDescriptors(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == obj->map()->NumberOfOwnDescriptors()");
        let first = InternalIndex::new(0);
        rt::check!(
            IsAccessorPair(DescriptorArray::GetStrongValue(
                Map::instance_descriptors(
                    HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow()
                )
                .op_arrow(),
                first
            )),
            V8_Fatal,
            c"IsAccessorPair( obj->map()->instance_descriptors()->GetStrongValue(first))"
        );
        let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(42).base),
            isolate,
        );
        JSObject::SetOwnPropertyIgnoreAttributes(
            obj,
            DirectHandle_Name::new_String__DirectHandle_String_(foo_str),
            value,
            NONE,
        )
        .Check();
        let _cmp = CmpEQImpl_i32_i32(
            1,
            Map::NumberOfOwnDescriptors(
                HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base).op_arrow(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == obj->map()->NumberOfOwnDescriptors()");
        let index = FieldIndex::ForDescriptor(
            HeapObject::map(&raw const (*obj.op_arrow().op_arrow().op_arrow()).base.base),
            first,
        );
        let the_value = JSObject::RawFastPropertyAt(obj.op_arrow().op_arrow().op_arrow(), index).base;
        rt::check!(IsSmi_Tagged_Object(the_value), V8_Fatal, c"IsSmi(the_value)");
        let _cmp = CmpEQImpl_i32_i32(42, Smi::ToInt(the_value));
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    671,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                671,
            ),
            unique_ptr_b328::release({
                *t_4.p() = make_unique_e35e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureAccessorToNonExistingDataFieldHeavy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

// <Constness, Representation, FieldType> data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRFTData {
    pub constness: PropertyConstness,
    pub representation: Representation,
    pub type_: DirectHandle_FieldType,
}

pub unsafe fn CreateDummyOptimizedCode(isolate: *mut Isolate) -> Handle_Code {
    let mut buffer = rt::room!([u8; 1]);
    let mut desc = CodeDesc::new();
    desc.buffer = &raw mut buffer as *mut u8;
    desc.buffer_size = size_of::<[i8; 1]>() as i32;
    desc.instr_size = size_of::<[i8; 1]>() as i32;
    {
        let mut t_1 = rt::room!(Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(&raw mut t_1, isolate, &raw const desc, code_kind::TURBOFAN_JS);
        Factory_CodeBuilder::Build(Factory_CodeBuilder::set_deoptimization_data(
            Factory_CodeBuilder::set_empty_source_position_table(Factory_CodeBuilder::set_is_turbofanned(&raw mut t_1)),
            DeoptimizationData::Empty(isolate),
        ))
    }
}

pub unsafe fn CheckCodeObjectForDeopt(
    from: *const CRFTData,
    expected: *const CRFTData,
    code_field_type: DirectHandle_Code,
    code_field_repr: DirectHandle_Code,
    code_field_const: DirectHandle_Code,
    expected_deopt: bool,
) {
    if !FieldType::Equals((*from).type_.op_deref(), (*expected).type_.op_deref()) {
        let _cmp = CmpEQImpl_bool_bool(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_type->marked_for_deoptimization()");
    } else {
        rt::check!(
            !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!code_field_type->marked_for_deoptimization()"
        );
    }
    if !(*from).representation.Equals((*expected).representation) {
        let _cmp = CmpEQImpl_bool_bool(
            expected_deopt,
            Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_repr->marked_for_deoptimization()");
    } else {
        rt::check!(
            !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!code_field_repr->marked_for_deoptimization()"
        );
    }
    if !code_field_const.is_null() {
        if (*from).constness != (*expected).constness {
            let _cmp = CmpEQImpl_bool_bool(
                expected_deopt,
                Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow().op_arrow()),
            );
            rt::check!(_cmp, V8_Fatal, c"expected_deopt == code_field_const->marked_for_deoptimization()");
        } else {
            rt::check!(
                !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow().op_arrow()),
                V8_Fatal,
                c"!code_field_const->marked_for_deoptimization()"
            );
        }
    }
}

// This test ensures that field generalization at |property_index| is done
// correctly independently of the fact that the |map| is detached from
// transition tree or not.
//
//  {} - p0 - p1 - p2: |detach_point_map|
//                  |
//                  X - detached at |detach_property_at_index|
//                  |
//                  + - p3 - p4: |map|
//
// Detaching does not happen if |detach_property_at_index| is -1.
//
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
    let is_detached_map: bool = detach_property_at_index >= 0;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    let mut detach_point_map = DirectHandle_Map::new();
    for i in 0..kPropCount {
        if i == property_index {
            map = DirectHandle_Map::new_Map(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        } else {
            map = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    if is_detached_map {
        detach_point_map = DirectHandle_Map::new_Map(ReconfigureProperty(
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
        rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
        rt::check!(
            Expectations::Check_i32(
                expectations,
                detach_point_map.op_deref(),
                Map::NumberOfOwnDescriptors(detach_point_map.op_arrow().op_arrow().op_arrow())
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
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(map.op_arrow().op_arrow().op_arrow(), InternalIndex::new(property_index as usize)),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let new_map = DirectHandle_Map::new_Map(ReconfigureProperty(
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
    rt::check!(!Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!new_map->is_deprecated()");
    rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
    let mut should_deopt: bool = false;
    if is_detached_map {
        rt::check!(!Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_stable()");
        rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
        let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        should_deopt = expected_alert as i32 == kFieldOwnerDependency as i32
            && !Map::is_deprecated(field_owner.op_arrow().op_arrow());
    } else if expected_alert as i32 == kDeprecation as i32 {
        rt::check!(!Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_stable()");
        rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
        rt::check!(Map::is_deprecated(field_owner.op_arrow().op_arrow()), V8_Fatal, c"field_owner->is_deprecated()");
        should_deopt = false;
    } else {
        rt::check!(!Map::is_deprecated(field_owner.op_arrow().op_arrow()), V8_Fatal, c"!field_owner->is_deprecated()");
        rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        should_deopt = expected_alert as i32 == kFieldOwnerDependency as i32;
    }
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new_Code(code_field_const),
        should_deopt,
    );
    // Check that all previous maps are not stable.
    let mut tmp: Tagged_Map = new_map.op_deref();
    loop {
        let back = Tagged_Object::new_TaggedImpl_1_usize(Map::GetBackPointer(tmp.op_arrow()).base);
        if IsUndefined(back) {
            break;
        }
        tmp = Cast_Map_Object_Tagged(back, SourceLocation::CurrentIfDebug());
        rt::check!(!Map::is_stable(tmp.op_arrow()), V8_Fatal, c"!tmp->is_stable()");
    }
    // Update all deprecated maps and check that they are now the same.
    let updated_map = Map::Update(isolate, map);
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    CheckMigrationTarget(isolate, map.op_deref(), updated_map.op_deref());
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
    while i < size_of::<[i8; 3]>() as i32 {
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
        while i < size_of::<[i8; 2]>() as i32 {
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    917,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                917,
            ),
            unique_ptr_a5c7::release({
                *t_4.p() = make_unique_e9ba();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    929,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                929,
            ),
            unique_ptr_9f71::release({
                *t_4.p() = make_unique_a1a0();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    943,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                943,
            ),
            __Cr_unique_ptr_53c6_a53c6::release({
                *t_4.p() = make_unique_fc39();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    958,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                958,
            ),
            unique_ptr_6998::release({
                *t_4.p() = make_unique_abe4();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        new_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    973,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                973,
            ),
            __Cr_unique_ptr_8fa4_28fa4::release({
                *t_4.p() = make_unique_b0e5();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1005,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1005,
            ),
            unique_ptr_f70a::release({
                *t_4.p() = make_unique_d6a4();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1019,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1019,
            ),
            unique_ptr_63e9::release({
                *t_4.p() = make_unique_e89e();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let none_type = FieldType::None__Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1033,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1033,
            ),
            unique_ptr_fb61::release({
                *t_4.p() = make_unique_b9c6();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1048,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1048,
            ),
            unique_ptr_bf09::release({
                *t_4.p() = make_unique_cbdb();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeNoneFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let pair = DirectHandle_AccessorPair::new_AccessorPair(CreateAccessorPair(isolate, true, true));
        let kAccessorProp: i32 = kPropCount / 2;
        rt::large!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut map = initial_map;
        for i in 0..kPropCount {
            if i == kAccessorProp {
                map = DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(expectations, map, NONE, pair));
            } else {
                map = DirectHandle_Map::new_Map(Expectations::AddDataField(
                    expectations,
                    map,
                    NONE,
                    property_constness::kMutable,
                    Representation::Smi(),
                    any_type,
                ));
            }
        }
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
        rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
        // Create new maps by generalizing representation of propX field.
        let mut maps = array_DirectHandle_Map_7::new();
        for i in 0..kPropCount {
            if i == kAccessorProp {
                // Skip accessor property reconfiguration.
                *array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize) =
                    *array_DirectHandle_Map_7::op_index(&raw mut maps, i.wrapping_sub(1) as usize);
                continue;
            }
            let new_map = DirectHandle_Map::new_Map(ReconfigureProperty(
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
            rt::check!(!Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_stable()");
            rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
            let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
            rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
            rt::check!(
                i == 0
                    || Map::is_deprecated(
                        (*array_DirectHandle_Map_7::op_index(&raw mut maps, i.wrapping_sub(1) as usize))
                            .op_arrow()
                            .op_arrow()
                            .op_arrow()
                    ),
                V8_Fatal,
                c"i == 0 || maps[i - 1]->is_deprecated()"
            );
            rt::check!(
                !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
                V8_Fatal,
                c"!new_map->is_deprecated()"
            );
            rt::check!(
                Expectations::Check(expectations, new_map.op_deref()),
                V8_Fatal,
                c"expectations.Check(*new_map)"
            );
        }
        let active_map = *array_DirectHandle_Map_7::op_index(&raw mut maps, (kPropCount - 1) as usize);
        rt::check!(
            !Map::is_deprecated(active_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!active_map->is_deprecated()"
        );
        // Update all deprecated maps and check that they are now the same.
        let mut updated_map = Map::Update(isolate, map);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(isolate, map.op_deref(), updated_map.op_deref());
        for i in 0..kPropCount {
            updated_map = Map::Update(isolate, *array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize));
            let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
            rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
            CheckMigrationTarget(
                isolate,
                (*array_DirectHandle_Map_7::op_index(&raw mut maps, i as usize)).op_deref(),
                updated_map.op_deref(),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1066,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1066,
            ),
            unique_ptr_a441::release({
                *t_4.p() = make_unique_4679();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_GeneralizeFieldWithAccessorProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

// This test ensures that field generalization is correctly propagated from one
// branch of transition tree (|map2|) to another (|map|).
//
//             + - p2B - p3 - p4: |map2|
//             |
//  {} - p0 - p1 - p2A - p3 - p4: |map|
//
// where "p2A" and "p2B" differ only in the attributes.
//
pub unsafe fn TestReconfigureDataFieldAttribute_GeneralizeField(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
    expected_alert: ChangeAlertMechanism,
) {
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let kSplitProp: i32 = kPropCount / 2;
    rt::large!(expectations2, Expectations);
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
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        expectations2,
        map2,
        READ_ONLY,
        (*to).constness,
        (*to).representation,
        (*to).type_,
    ));
    for _ in kSplitProp.wrapping_add(1)..kPropCount {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations2,
            map2,
            NONE,
            (*to).constness,
            (*to).representation,
            (*to).type_,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let code_src_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(map.op_arrow().op_arrow().op_arrow(), InternalIndex::new(kSplitProp as usize)),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(map2.op_arrow().op_arrow().op_arrow(), InternalIndex::new(kSplitProp as usize)),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_src_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_src_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(
        !Code::marked_for_deoptimization(code_src_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_src_field_const->marked_for_deoptimization()"
    );
    rt::check!(Expectations::Check(expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    for i in kSplitProp..kPropCount {
        Expectations::SetDataField(
            expectations,
            i,
            (*expected).constness,
            (*expected).representation,
            (*expected).type_,
        );
    }
    if expected_alert as i32 == kDeprecation as i32 {
        rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
        rt::check!(
            !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
            V8_Fatal,
            c"!code_field_type->marked_for_deoptimization()"
        );
        rt::check!(
            !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
            V8_Fatal,
            c"!code_field_repr->marked_for_deoptimization()"
        );
        rt::check!(
            !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
            V8_Fatal,
            c"!code_field_const->marked_for_deoptimization()"
        );
        let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::Update(isolate, map);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
        CheckMigrationTarget(isolate, map.op_deref(), updated_map.op_deref());
    } else {
        rt::check!(
            expected_alert as i32 == kFieldOwnerDependency as i32 || expected_alert as i32 == kNoAlert as i32,
            V8_Fatal,
            c"expected_alert == kFieldOwnerDependency || expected_alert == kNoAlert"
        );
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        let expect_deopt: bool = expected_alert as i32 == kFieldOwnerDependency as i32;
        CheckCodeObjectForDeopt(
            from,
            expected,
            DirectHandle_Code::new_Code(code_field_type),
            DirectHandle_Code::new_Code(code_field_repr),
            DirectHandle_Code::new_Code(code_field_const),
            expect_deopt,
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
        let updated_map = Map::Update(isolate, map);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), updated_map.op_deref());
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1266,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1266,
            ),
            __Cr_unique_ptr_7972_ac5accce738d7972::release({
                *t_4.p() = make_unique_5566();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1297,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1297,
            ),
            unique_ptr_ea6b::release({
                *t_4.p() = make_unique_64c4();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1330,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1330,
            ),
            unique_ptr_6d6e::release({
                *t_4.p() = make_unique_9b2a();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        new_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1365,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1365,
            ),
            unique_ptr_cf07::release({
                *t_4.p() = make_unique_c425();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1448,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1448,
            ),
            unique_ptr_539c::release({
                *t_4.p() = make_unique_0999();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

// Checks that given |map| is NOT deprecated, equals to given |new_map| and
// matches expectations.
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
        map: DirectHandle_Map,
        new_map: DirectHandle_Map,
        expectations: *const Expectations,
    ) {
        rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
        // Update deprecated |map|, it should become |new_map|.
        let updated_map = Map::Update(isolate, map);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    }
}

// Checks that given |map| is NOT deprecated and matches expectations.
// |new_map| is unrelated to |map|.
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
        map: DirectHandle_Map,
        new_map: DirectHandle_Map,
        expectations: *const Expectations,
    ) {
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
        rt::check!(Map::is_stable(new_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"new_map->is_stable()");
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
    }
}

// Checks that given |map| is NOT deprecated, and |new_map| is a result of going
// dictionary mode.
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
        map: DirectHandle_Map,
        new_map: DirectHandle_Map,
        expectations: *const Expectations,
    ) {
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map != *new_map");
        rt::check!(
            IsUndefined_Tagged_HeapObject(Map::GetBackPointer(new_map.op_arrow().op_arrow().op_arrow())),
            V8_Fatal,
            c"IsUndefined(new_map->GetBackPointer())"
        );
        rt::check!(
            !Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!new_map->is_deprecated()"
        );
        rt::check!(
            Expectations::CheckNormalized(expectations, new_map.op_deref()),
            V8_Fatal,
            c"expectations.CheckNormalized(*new_map)"
        );
    }
}

// This test ensures that field generalization is correctly propagated from one
// branch of transition tree (|map2|) to another (|map1|).
//
//             + - p2B - p3 - p4: |map2|
//             |
//  {} - p0 - p1: |map|
//             |
//             + - p2A - p3 - p4: |map1|
//                        |
//                        + - the property customized by the TestConfig provided
//
// where "p2A" and "p2B" differ only in the attributes.
//
pub unsafe fn TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckNormalize(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckNormalize,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckNormalize::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_7dbe9(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_31d60(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_364ef(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckSameMap_Isolate_ptr_TestConfig_ptr_CheckSameMap_ptr_154_f76dc(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckSameMap,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig::UpdateExpectations(config, kCustomPropIndex, &raw mut expectations1);
    CheckSameMap::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_34ef0(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckUnrelated,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    CheckUnrelated::Check(checker, isolate, map1, new_map, &raw const expectations1);
}

pub unsafe fn field_type_tracking_unittest_TestReconfigureProperty_CustomPropertyAfterTargetMap_TestConfig_CheckUnrelated_Isolate_ptr_TestConfig_ptr_CheckUnrelated_ptr_1_465f1(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig,
    checker: *mut CheckUnrelated,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    let kCustomPropIndex: i32 = kPropCount - 2;
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    let kSplitProp: i32 = 2;
    let _cmp = CmpLTImpl_i32_i32(kSplitProp, kCustomPropIndex);
    rt::check!(_cmp, V8_Fatal, c"kSplitProp < kCustomPropIndex");
    let constness: PropertyConstness = property_constness::kMutable;
    let representation = Representation::Smi();
    // Create common part of transition tree.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kSplitProp {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create branch to |map1|.
    let mut map1 = map;
    let mut expectations1 = *expectations;
    for _ in kSplitProp..kCustomPropIndex {
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map1 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations1,
            map1,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map1->is_deprecated()");
    rt::check!(Map::is_stable(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
    // Create another branch in transition tree (property at index |kSplitProp|
    // has different attributes), initialize expectations.
    let mut map2 = map;
    let mut expectations2 = *expectations;
    map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
        &raw mut expectations2,
        map2,
        READ_ONLY,
        constness,
        representation,
        any_type,
    ));
    for _ in kSplitProp.wrapping_add(1)..kCustomPropIndex {
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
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
        map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
            &raw mut expectations2,
            map2,
            NONE,
            constness,
            representation,
            any_type,
        ));
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Reconfigure attributes of property |kSplitProp| of |map2| to NONE, which
    // should generalize representations in |map1|.
    let new_map = DirectHandle_Map::new_Map(MapUpdater::ReconfigureExistingProperty(
        isolate,
        map2,
        InternalIndex::new(kSplitProp as usize),
        property_kind::kData,
        NONE,
        property_constness::kConst,
    ));
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(&raw const expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1618,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1618,
            ),
            unique_ptr_5f05::release({
                *t_4.p() = make_unique_287b();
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
    pub js_func_: Handle_JSFunction,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameDataConstantAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func_: Handle_JSFunction::new() };
        let factory = Isolate::factory(isolate);
        this.js_func_ = Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                factory as *mut FactoryBase_Factory,
            )),
        );
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        // Add the same data constant property at both transition tree branches.
        Expectations::AddDataConstant(
            expectations,
            map,
            NONE,
            DirectHandle_JSFunction::new_JSFunction((*this).js_func_),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1649,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1649,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1649,
            ),
            __Cr_unique_ptr_0820_b0820::release({
                *t_4.p() = make_unique_65d1();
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
    pub js_func1_: Handle_JSFunction,
    pub js_func2_: Handle_JSFunction,
    pub function_type_: DirectHandle_FieldType,
}

impl
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig
{
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self {
            js_func1_: Handle_JSFunction::new(),
            js_func2_: Handle_JSFunction::new(),
            function_type_: DirectHandle_FieldType::new(),
        };
        let factory = Isolate::factory(isolate);
        let name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        ));
        let sloppy_map = DirectHandle_Map::new_Map(Map::CopyInitialMap(
            isolate,
            DirectHandle_Map::new_Map(Isolate::function_map(isolate)),
        ));
        let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
            factory,
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
            builtin::Illegal,
            0,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        this.function_type_ = FieldType::Class_DirectHandle_Map(sloppy_map, isolate);
        rt::check!(Map::is_stable(sloppy_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"sloppy_map->is_stable()");
        {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                info,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            this.js_func1_ =
                Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(&raw mut t_1, sloppy_map));
        }
        {
            let mut t_2 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_2,
                isolate,
                info,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            this.js_func2_ =
                Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(&raw mut t_2, sloppy_map));
        }
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        let js_func = DirectHandle_JSFunction::new_JSFunction(*if branch_id == 1 {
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1699,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1699,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1699,
            ),
            unique_ptr_638d::release({
                *t_4.p() = make_unique_0822();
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
    pub js_func_: Handle_JSFunction,
    pub pair_: Handle_AccessorPair,
}

impl
    FieldTypeTrackingTest_ReconfigureDataFieldAttribute_DataConstantToAccConstantAfterTargetMap_Test_TestBody_TestConfig
{
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { js_func_: Handle_JSFunction::new(), pair_: Handle_AccessorPair::new() };
        let factory = Isolate::factory(isolate);
        this.js_func_ = Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                factory as *mut FactoryBase_Factory,
            )),
        );
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            Expectations::AddDataConstant(
                expectations,
                map,
                NONE,
                DirectHandle_JSFunction::new_JSFunction((*this).js_func_),
            )
        } else {
            DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(
                expectations,
                map,
                NONE,
                DirectHandle_AccessorPair::new_AccessorPair((*this).pair_),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1733,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1733,
            ),
            unique_ptr_eae8::release({
                *t_4.p() = make_unique_efcb();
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
    pub pair_: Handle_AccessorPair,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_SameAccessorConstantAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair_: Handle_AccessorPair::new() };
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        // Add the same accessor constant property at both transition tree
        // branches.
        DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(
            expectations,
            map,
            NONE,
            DirectHandle_AccessorPair::new_AccessorPair((*this).pair_),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1763,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1763,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1763,
            ),
            unique_ptr_e6f7::release({
                *t_4.p() = make_unique_5505();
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
    pub pair1_: Handle_AccessorPair,
    pub pair2_: Handle_AccessorPair,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToAccFieldAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { pair1_: Handle_AccessorPair::new(), pair2_: Handle_AccessorPair::new() };
        this.pair1_ = CreateAccessorPair(isolate, true, true);
        this.pair2_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        let pair = DirectHandle_AccessorPair::new_AccessorPair(*if branch_id == 1 {
            &raw mut (*this).pair1_
        } else {
            &raw mut (*this).pair2_
        });
        DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(expectations, map, NONE, pair))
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
                DirectHandle_AccessorPair::new_AccessorPair((*this).pair2_),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1807,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1807,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1807,
            ),
            unique_ptr_5639::release({
                *t_4.p() = make_unique_5ccc();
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
    pub pair_: Handle_AccessorPair,
}

impl FieldTypeTrackingTest_ReconfigureDataFieldAttribute_AccConstantToDataFieldAfterTargetMap_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, pair_: Handle_AccessorPair::new() };
        this.pair_ = CreateAccessorPair(isolate, true, true);
        this
    }

    #[inline]
    pub unsafe fn AddPropertyAtBranch(
        this: *mut Self,
        branch_id: i32,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        rt::check!(branch_id == 1 || branch_id == 2, V8_Fatal, c"branch_id == 1 || branch_id == 2");
        if branch_id == 1 {
            DirectHandle_Map::new_Map(Expectations::AddAccessorConstant(
                expectations,
                map,
                NONE,
                DirectHandle_AccessorPair::new_AccessorPair((*this).pair_),
            ))
        } else {
            let any_type = FieldType::Any_Isolate_ptr((*this).isolate_);
            DirectHandle_Map::new_Map(Expectations::AddDataField(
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

// This test ensures that in-place field generalization is correctly propagated
// from one branch of transition tree (|map2|) to another (|map|).
//
//   + - p0 - p1 - p2A - p3 - p4: |map|
//   |
//  ek
//   |
//  {} - p0 - p1 - p2B - p3 - p4: |map2|
//
// where "p2A" and "p2B" differ only in the representation/field type.
//
pub unsafe fn TestReconfigureElementsKind_GeneralizeFieldInPlace(
    isolate: *mut Isolate,
    from: *const CRFTData,
    to: *const CRFTData,
    expected: *const CRFTData,
) {
    rt::large!(expectations, Expectations);
    Expectations::ctor_ElementsKind(expectations, isolate, PACKED_SMI_ELEMENTS);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = Factory::NewContextfulMapForCurrentContext(
        Isolate::factory(isolate),
        JS_ARRAY_TYPE,
        JSArray::kHeaderSize,
        PACKED_SMI_ELEMENTS,
        0,
        allocation_type::kMap,
    );
    Map::SetConstructor(
        initial_map.op_arrow().op_arrow(),
        Tagged_Object::new_TaggedImpl_1_usize(Isolate::object_function(isolate).op_deref().base.base),
        UPDATE_WRITE_BARRIER,
    );
    let mut map = initial_map;
    map = Expectations::AsElementsKind(expectations, map, PACKED_ELEMENTS);
    for _ in 0..kPropCount {
        map = Expectations::AddDataField(
            expectations,
            DirectHandle_Map::new_Map(map),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    rt::check!(Map::is_stable(map.op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    // Create another branch in transition tree (property at index |kDiffProp|
    // has different attributes), initialize expectations.
    let kDiffProp: i32 = kPropCount / 2;
    rt::large!(expectations2, Expectations);
    Expectations::ctor_ElementsKind(expectations2, isolate, PACKED_SMI_ELEMENTS);
    let mut map2 = DirectHandle_Map::new_Map(initial_map);
    for i in 0..kPropCount {
        if i == kDiffProp {
            map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
                expectations2,
                map2,
                NONE,
                (*to).constness,
                (*to).representation,
                (*to).type_,
            ));
        } else {
            map2 = DirectHandle_Map::new_Map(Expectations::AddDataField(
                expectations2,
                map2,
                NONE,
                (*from).constness,
                (*from).representation,
                (*from).type_,
            ));
        }
    }
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
    rt::check!(Expectations::Check(expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(map.op_arrow().op_arrow(), InternalIndex::new(kDiffProp as usize)),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Reconfigure elements kinds of |map2|, which should generalize
    // representations in |map|.
    let new_map: DirectHandle_Map = {
        rt::large!(t_1, MapUpdater);
        MapUpdater::ctor(t_1, isolate, map2);
        MapUpdater::ReconfigureElementsKind(t_1, PACKED_ELEMENTS)
    };
    rt::check!(!Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_stable()");
    rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
    let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map2 != *new_map");
    rt::check!(Expectations::Check(expectations2, map2.op_deref()), V8_Fatal, c"expectations2.Check(*map2)");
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
    rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map.op_deref(), new_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*map == *new_map");
    let _cmp = CmpEQImpl_bool_bool(
        IsGeneralizableTo_PropertyConstness((*to).constness, (*from).constness),
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"IsGeneralizableTo(to.constness, from.constness) == !code_field_const->marked_for_deoptimization()"
    );
    CheckCodeObjectForDeopt(
        from,
        expected,
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new(),
        false,
    );
    rt::check!(!Map::is_deprecated(new_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!new_map->is_deprecated()");
    rt::check!(Expectations::Check(expectations, new_map.op_deref()), V8_Fatal, c"expectations.Check(*new_map)");
    let updated_map = Map::Update(isolate, DirectHandle_Map::new_Map(map));
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*new_map == *updated_map");
    // Ensure Map::FindElementsKindTransitionedMap() is able to find the
    // transitioned map.
    let mut map_list: [DirectHandle_Map; 1] = [updated_map];
    let transitioned_map = Map::FindElementsKindTransitionedMap(
        map2.op_arrow().op_arrow().op_arrow(),
        isolate,
        span_DirectHandle_Map::new_1(&raw mut map_list),
        concurrency_mode::kSynchronous,
    );
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(updated_map.op_deref(), transitioned_map);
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1957,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1957,
            ),
            unique_ptr_2895::release({
                *t_4.p() = make_unique_7299();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    1984,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                1984,
            ),
            unique_ptr_7cb6::release({
                *t_4.p() = make_unique_32b5();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2013,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2013,
            ),
            unique_ptr_19d1::release({
                *t_4.p() = __Cr_make_unique_1abb_712_f1abb();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let mut current_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
        let mut new_type =
            FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        new_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2044,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2044,
            ),
            unique_ptr_b026::release({
                *t_4.p() = make_unique_78b7();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2119,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2119,
            ),
            unique_ptr_fad8::release({
                *t_4.p() = make_unique_4e10();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigureElementsKind_GeneralizeHeapObjectFieldToTagged_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        rt::large!(expectations, Expectations);
        Expectations::ctor(expectations, isolate);
        // Create a map, add required properties to it and initialize expectations.
        let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
        let mut map = initial_map;
        for _ in 0..kPropCount {
            map = DirectHandle_Map::new_Map(Expectations::AddDataField(
                expectations,
                map,
                NONE,
                property_constness::kMutable,
                Representation::Smi(),
                any_type,
            ));
        }
        rt::check!(!Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->is_deprecated()");
        rt::check!(Map::is_stable(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_stable()");
        // Generalize representation of property at index |kSplitProp|.
        let kSplitProp: i32 = kPropCount / 2;
        let mut split_map = DirectHandle_Map::new();
        let mut map2 = initial_map;
        for i in 0..kSplitProp.wrapping_add(1) {
            if i == kSplitProp {
                split_map = map2;
            }
            let name = v8_TestWithIsolate::MakeName(this as *mut v8_TestWithIsolate, c"prop".as_ptr(), i);
            let target =
                MaybeDirectHandle_Map::new_Map_MaybeHandle_Map(TransitionsAccessor::SearchTransition_Isolate_ptr(
                    isolate,
                    map2,
                    Tagged_Name::new_String_(name.op_deref()),
                    property_kind::kData,
                    NONE,
                ));
            rt::check!(!target.is_null(), V8_Fatal, c"!target.is_null()");
            map2 = target.ToHandleChecked();
        }
        map2 = DirectHandle_Map::new_Map(ReconfigureProperty(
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
            Expectations::Check_i32(expectations, split_map.op_deref(), kSplitProp),
            V8_Fatal,
            c"expectations.Check(*split_map, kSplitProp)"
        );
        rt::check!(
            Expectations::Check_i32(expectations, map2.op_deref(), kSplitProp.wrapping_add(1)),
            V8_Fatal,
            c"expectations.Check(*map2, kSplitProp + 1)"
        );
        rt::check!(Map::is_deprecated(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->is_deprecated()");
        rt::check!(
            !Map::is_deprecated(split_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!split_map->is_deprecated()"
        );
        rt::check!(Map::is_stable(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map2->is_stable()");
        rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
        // Fill in transition tree of |map2| so that it can't have more transitions.
        for i in 0..TransitionsAccessor::kMaxNumberOfTransitions {
            rt::check!(
                TransitionsAccessor::CanHaveMoreTransitions(isolate, map2),
                V8_Fatal,
                c"TransitionsAccessor::CanHaveMoreTransitions(isolate, map2)"
            );
            let name = v8_TestWithIsolate::MakeName(this as *mut v8_TestWithIsolate, c"foo".as_ptr(), i);
            Map::CopyWithField(
                isolate,
                map2,
                DirectHandle_Name::new_String__DirectHandle_String_(name),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2155,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2155,
            ),
            unique_ptr_70bc::release({
                *t_4.p() = make_unique_380f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_ReconfigurePropertySplitMapTransitionsOverflow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

//
// A set of tests involving special transitions (such as elements kind
// transition, observed transition or prototype transition).
//
// This test ensures that field generalization is correctly propagated from one
// branch of transition tree (|map2|) to another (|map|).
//
//                            p4B: |map_b|
//                             ^
//                             |
//                             * - special transition
//                             |
//  {} - p0 - p1 - p2A - p3 - p4A: |map_a|
//
// where "p4A" and "p4B" are exactly the same properties.
//
// UpdateDirectionCheck::kFwd checks if updates to map_a propagate to map_b,
// whereas UpdateDirectionCheck::kBwd checks if updates to map_b propagate back
// to map_a.
//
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
    rt::large!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle_Map::new_Map(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Map::is_stable(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    rt::check!(Map::owns_descriptors(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->owns_descriptors()");
    let mut map_b =
        FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle_Map::new_Map(map_a),
            &raw mut expectations_b,
        );
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
    rt::check!(Map::is_stable(map_b.op_arrow().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.op_deref()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .op_arrow()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let mut updated_maps: [DirectHandle_Map; 7] = {
        rt::large!(v_1, [DirectHandle_Map; 7]);
        rt::construct_array(v_1 as *mut DirectHandle_Map, 7usize, |e_2| *e_2 = DirectHandle_Map::new());
        *v_1
    };
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle_Map::new_Map(map_a);
        let mut new_map_b = DirectHandle_Map::new_Map(map_b);
        let map_to_change = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
            &raw mut map_a
        } else {
            &raw mut map_b
        });
        let changed_map = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize) = changed_map;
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
                Expectations::Check(expectations_a, new_map_a.op_deref()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(Map::prototype(new_map_b.op_arrow().op_arrow().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_to_change.op_deref(), changed_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .op_arrow()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(changed_map.op_deref(), changed_map2.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle_Map::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_a.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_b.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(new_map_b.op_arrow().op_arrow().op_arrow())),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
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
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new_Code(code_field_const),
        expected_alert as i32 == kFieldOwnerDependency as i32,
    );
    let active_map: DirectHandle_Map = updated_maps[6];
    let old_map = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.op_deref(), updated_map.op_deref());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize)).op_deref(),
            updated_map.op_deref(),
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
    rt::large!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle_Map::new_Map(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Map::is_stable(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    rt::check!(Map::owns_descriptors(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->owns_descriptors()");
    let mut map_b =
        FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle_Map::new_Map(map_a),
            &raw mut expectations_b,
        );
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
    rt::check!(Map::is_stable(map_b.op_arrow().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.op_deref()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .op_arrow()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let mut updated_maps: [DirectHandle_Map; 7] = {
        rt::large!(v_1, [DirectHandle_Map; 7]);
        rt::construct_array(v_1 as *mut DirectHandle_Map, 7usize, |e_2| *e_2 = DirectHandle_Map::new());
        *v_1
    };
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle_Map::new_Map(map_a);
        let mut new_map_b = DirectHandle_Map::new_Map(map_b);
        let map_to_change = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
            &raw mut map_a
        } else {
            &raw mut map_b
        });
        let changed_map = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize) = changed_map;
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
                Expectations::Check(expectations_a, new_map_a.op_deref()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(Map::prototype(new_map_b.op_arrow().op_arrow().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_to_change.op_deref(), changed_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .op_arrow()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(changed_map.op_deref(), changed_map2.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle_Map::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_a.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_b.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(new_map_b.op_arrow().op_arrow().op_arrow())),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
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
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new_Code(code_field_const),
        expected_alert as i32 == kFieldOwnerDependency as i32,
    );
    let active_map: DirectHandle_Map = updated_maps[6];
    let old_map = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.op_deref(), updated_map.op_deref());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize)).op_deref(),
            updated_map.op_deref(),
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
    rt::large!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle_Map::new_Map(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Map::is_stable(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    rt::check!(Map::owns_descriptors(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->owns_descriptors()");
    let mut map_b =
        FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle_Map::new_Map(map_a),
            &raw mut expectations_b,
        );
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
    rt::check!(Map::is_stable(map_b.op_arrow().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.op_deref()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .op_arrow()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let mut updated_maps: [DirectHandle_Map; 7] = {
        rt::large!(v_1, [DirectHandle_Map; 7]);
        rt::construct_array(v_1 as *mut DirectHandle_Map, 7usize, |e_2| *e_2 = DirectHandle_Map::new());
        *v_1
    };
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle_Map::new_Map(map_a);
        let mut new_map_b = DirectHandle_Map::new_Map(map_b);
        let map_to_change = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
            &raw mut map_a
        } else {
            &raw mut map_b
        });
        let changed_map = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize) = changed_map;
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
                Expectations::Check(expectations_a, new_map_a.op_deref()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(Map::prototype(new_map_b.op_arrow().op_arrow().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_to_change.op_deref(), changed_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .op_arrow()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(changed_map.op_deref(), changed_map2.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle_Map::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_a.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_b.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(new_map_b.op_arrow().op_arrow().op_arrow())),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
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
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new_Code(code_field_const),
        expected_alert as i32 == kFieldOwnerDependency as i32,
    );
    let active_map: DirectHandle_Map = updated_maps[6];
    let old_map = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.op_deref(), updated_map.op_deref());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize)).op_deref(),
            updated_map.op_deref(),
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
    rt::large!(expectations_a, Expectations);
    Expectations::ctor(expectations_a, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let mut map_a = Map::Create(isolate, 0);
    for _ in 0..kPropCount {
        map_a = Expectations::AddDataField(
            expectations_a,
            DirectHandle_Map::new_Map(map_a),
            NONE,
            (*from).constness,
            (*from).representation,
            (*from).type_,
        );
    }
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Map::is_stable(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->is_stable()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    let mut expectations_b = *expectations_a;
    rt::check!(Map::owns_descriptors(map_a.op_arrow().op_arrow()), V8_Fatal, c"map_a->owns_descriptors()");
    let mut map_b =
        FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
            config,
            DirectHandle_Map::new_Map(map_a),
            &raw mut expectations_b,
        );
    rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
    rt::check!(Expectations::Check(expectations_a, map_a.op_deref()), V8_Fatal, c"expectations_a.Check(*map_a)");
    rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
    rt::check!(Map::is_stable(map_b.op_arrow().op_arrow()), V8_Fatal, c"map_b->is_stable()");
    rt::check!(
        Expectations::Check(&raw const expectations_b, map_b.op_deref()),
        V8_Fatal,
        c"expectations_b.Check(*map_b)"
    );
    // Create dummy optimized code object to test correct dependencies
    // on the field owner.
    let code_field_type = CreateDummyOptimizedCode(isolate);
    let code_field_repr = CreateDummyOptimizedCode(isolate);
    let code_field_const = CreateDummyOptimizedCode(isolate);
    let field_owner = Handle_Map::new_Tagged_Map_Isolate_ptr(
        Map::FindFieldOwner(
            (*if direction == update_direction_check::kFwd { &raw mut map_b } else { &raw mut map_a })
                .op_arrow()
                .op_arrow(),
            InternalIndex::new(0),
        ),
        isolate,
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_type,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldTypeGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_repr,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldRepresentationGroup),
    );
    DependentCode::InstallDependency(
        isolate,
        code_field_const,
        Handle_7125::new_Map(field_owner),
        Flags_DependencyGroup_u32::new_DependencyGroup(DependentCode::kFieldConstGroup),
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_type.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_type->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_repr.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_repr->marked_for_deoptimization()"
    );
    rt::check!(
        !Code::marked_for_deoptimization(code_field_const.op_arrow().op_arrow()),
        V8_Fatal,
        c"!code_field_const->marked_for_deoptimization()"
    );
    // Create new maps by generalizing representation of propX field.
    let mut updated_maps: [DirectHandle_Map; 7] = {
        rt::large!(v_1, [DirectHandle_Map; 7]);
        rt::construct_array(v_1 as *mut DirectHandle_Map, 7usize, |e_2| *e_2 = DirectHandle_Map::new());
        *v_1
    };
    for i in 0..kPropCount {
        let mut new_map_a = DirectHandle_Map::new_Map(map_a);
        let mut new_map_b = DirectHandle_Map::new_Map(map_b);
        let map_to_change = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
            &raw mut map_a
        } else {
            &raw mut map_b
        });
        let changed_map = DirectHandle_Map::new_Map(ReconfigureProperty(
            isolate,
            map_to_change,
            InternalIndex::new(i as usize),
            property_kind::kData,
            NONE,
            (*to).representation,
            (*to).type_,
        ));
        *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize) = changed_map;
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
                Expectations::Check(expectations_a, new_map_a.op_deref()),
                V8_Fatal,
                c"expectations_a.Check(*new_map_a)"
            );
        } else {
            new_map_b = changed_map;
            rt::check!(
                Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                V8_Fatal,
                c"expectations_b.Check(*new_map_b)"
            );
        }
        // Prototype transitions are always moved to the front. Thus both
        // branches are independent since we have two independent property
        // owners in each branch. However on UpdatePrototype we do propagate
        // field types between the branches. Thus we need to call the MapUpdater
        // once more for the changes to propagate.
        if Map::prototype(new_map_a.op_arrow().op_arrow().op_arrow())
            .base
            .base
            .op_ne_1_usize(Map::prototype(new_map_b.op_arrow().op_arrow().op_arrow()).base.base)
        {
            let mut tmp = *expectations_a;
            FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::Transition(
                config,
                new_map_a,
                &raw mut tmp,
            );
        }
        match expected_alert {
            kDeprecation => {
                rt::check!(
                    Map::is_deprecated(map_to_change.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"map_to_change->is_deprecated()"
                );
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_to_change.op_deref(), changed_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_to_change != *changed_map");
                rt::check!(
                    i == 0
                        || Map::is_deprecated(
                            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i.wrapping_sub(1) as isize))
                                .op_arrow()
                                .op_arrow()
                                .op_arrow()
                        ),
                    V8_Fatal,
                    c"i == 0 || updated_maps[i - 1]->is_deprecated()"
                );
                let changed_map2 = Map::Update(isolate, map_to_change);
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(changed_map.op_deref(), changed_map2.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*changed_map == *changed_map2");
                new_map_a = Map::Update(isolate, new_map_a);
                new_map_b = Map::Update(isolate, new_map_b);
                rt::check!(
                    !Map::is_deprecated(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_a.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_a->is_dictionary_map()"
                );
                rt::check!(
                    !Map::is_deprecated(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_deprecated()"
                );
                rt::check!(
                    !Map::is_dictionary_map(new_map_b.op_arrow().op_arrow().op_arrow()),
                    V8_Fatal,
                    c"!new_map_b->is_dictionary_map()"
                );
                // If Map::TryUpdate() manages to succeed the result must match the
                // result of Map::Update().
                let mut tmp_map = DirectHandle_Map::new();
                rt::check!(
                    Map::TryUpdate(isolate, map_a).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_a).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_a.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_a == *tmp_map");
                rt::check!(
                    Map::TryUpdate(isolate, map_b).ToHandle_Map_DirectHandle_Map_ptr(&raw mut tmp_map),
                    V8_Fatal,
                    c"Map::TryUpdate(isolate, map_b).ToHandle(&tmp_map)"
                );
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(new_map_b.op_deref(), tmp_map.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*new_map_b == *tmp_map");
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
                    V8_Fatal,
                    c"expectations_a.Check(*new_map_a)"
                );
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    !IsUndefined_Tagged_HeapObject(Map::GetBackPointer(new_map_b.op_arrow().op_arrow().op_arrow())),
                    V8_Fatal,
                    c"!IsUndefined(new_map_b->GetBackPointer())"
                );
            }
            kFieldOwnerDependency => {
                rt::check!(!Map::is_deprecated(map_a.op_arrow().op_arrow()), V8_Fatal, c"!map_a->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a == *new_map_a");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_a.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_a != *new_map_b");
                rt::check!(!Map::is_deprecated(map_b.op_arrow().op_arrow()), V8_Fatal, c"!map_b->is_deprecated()");
                let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_b.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b == *new_map_b");
                let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map_b.op_deref(), new_map_a.op_deref());
                rt::check!(_cmp, V8_Fatal, c"*map_b != *new_map_a");
                rt::check!(
                    Expectations::Check(&raw const expectations_b, new_map_b.op_deref()),
                    V8_Fatal,
                    c"expectations_b.Check(*new_map_b)"
                );
                rt::check!(
                    Expectations::Check(expectations_a, new_map_a.op_deref()),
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
        DirectHandle_Code::new_Code(code_field_type),
        DirectHandle_Code::new_Code(code_field_repr),
        DirectHandle_Code::new_Code(code_field_const),
        expected_alert as i32 == kFieldOwnerDependency as i32,
    );
    let active_map: DirectHandle_Map = updated_maps[6];
    let old_map = DirectHandle_Map::new_Map(*if direction == update_direction_check::kFwd {
        &raw mut map_a
    } else {
        &raw mut map_b
    });
    rt::check!(
        !Map::is_deprecated(active_map.op_arrow().op_arrow().op_arrow()),
        V8_Fatal,
        c"!active_map->is_deprecated()"
    );
    // Update all deprecated maps and check that they are now the same.
    let mut updated_map = Map::Update(isolate, old_map);
    let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
    rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
    CheckMigrationTarget(isolate, map_a.op_deref(), updated_map.op_deref());
    for i in 0..kPropCount {
        updated_map = Map::Update(isolate, *(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize));
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(active_map.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*active_map == *updated_map");
        CheckMigrationTarget(
            isolate,
            (*(&raw mut updated_maps as *mut DirectHandle_Map).offset(i as isize)).op_deref(),
            updated_map.op_deref(),
        );
    }
}

pub unsafe fn field_type_tracking_unittest_TestMultipleElementsKindTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_UpdateDirectionCheck_68cc4(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
    direction: UpdateDirectionCheck,
) {
    let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
    let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig;
            3] = [
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                FROZEN,
                FactoryBase_Factory::frozen_symbol(factory as *mut FactoryBase_Factory),
                HOLEY_FROZEN_ELEMENTS,
            ),
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                SEALED,
                FactoryBase_Factory::sealed_symbol(factory as *mut FactoryBase_Factory),
                HOLEY_SEALED_ELEMENTS,
            ),
            FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig::new(
                isolate,
                NONE,
                FactoryBase_Factory::nonextensible_symbol(factory as *mut FactoryBase_Factory),
                HOLEY_NONEXTENSIBLE_ELEMENTS,
            ),
        ];
        {
            let mut t_1 = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t_1 as *mut UpdateDirectionCheck) = update_direction_check::kFwd;
            *(&raw mut t_1 as *mut UpdateDirectionCheck).add(1) = update_direction_check::kBwd;
            let range_1 = initializer_list_UpdateDirectionCheck {
                __begin_: &raw mut t_1 as *const UpdateDirectionCheck,
                __size_: 2,
            };
            for direction in rt::each(range_1.begin(), range_1.end()) {
                let mut i: usize = 0;
                while i < size_of::<[i8; 3]>() {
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2433,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2433,
            ),
            unique_ptr_32f4::release({
                *t_4.p() = make_unique_e712();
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
    pub symbol: Handle_Symbol,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        attributes: PropertyAttributes,
        symbol: Handle_Symbol,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle_Map, expectations: *mut Expectations) -> Handle_Map {
        Expectations::SetElementsKind(expectations, (*this).elements_kind);
        Expectations::ChangeAttributesForAllProperties(expectations, (*this).attributes);
        Map::CopyForPreventExtensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle_Symbol::new_Symbol((*this).symbol),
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let mut configs: [FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig; 3] = [FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, FROZEN, FactoryBase_Factory::frozen_symbol(factory as *mut FactoryBase_Factory), HOLEY_FROZEN_ELEMENTS), FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, SEALED, FactoryBase_Factory::sealed_symbol(factory as *mut FactoryBase_Factory), HOLEY_SEALED_ELEMENTS), FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig::new(isolate, NONE, FactoryBase_Factory::nonextensible_symbol(factory as *mut FactoryBase_Factory), HOLEY_NONEXTENSIBLE_ELEMENTS)];
        {
            let mut t_1 = rt::room!([UpdateDirectionCheck; 2]);
            *(&raw mut t_1 as *mut UpdateDirectionCheck) = update_direction_check::kFwd;
            *(&raw mut t_1 as *mut UpdateDirectionCheck).add(1) = update_direction_check::kBwd;
            let range_1 = initializer_list_UpdateDirectionCheck {
                __begin_: &raw mut t_1 as *const UpdateDirectionCheck,
                __size_: 2,
            };
            for direction in rt::each(range_1.begin(), range_1.end()) {
                let mut i: usize = 0;
                while i < size_of::<[i8; 3]>() {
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2472,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2472,
            ),
            unique_ptr_ac81::release({
                *t_4.p() = __Cr_make_unique_6ec9_712_96ec9();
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
    pub symbol: Handle_Symbol,
    pub elements_kind: ElementsKind,
}

impl FieldTypeTrackingTest_ElementsKindTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        attributes: PropertyAttributes,
        symbol: Handle_Symbol,
        kind: ElementsKind,
    ) -> Self {
        Self { isolate, attributes, symbol, elements_kind: kind }
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle_Map, expectations: *mut Expectations) -> Handle_Map {
        let any_type = FieldType::Any_Isolate_ptr((*this).isolate);
        rt::check!(Map::owns_descriptors(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map->owns_descriptors()");
        Map::CopyWithField(
            (*this).isolate,
            map,
            DirectHandle_Name::new_String_(v8_TestWithIsolate::MakeString_Isolate_ptr(
                (*this).isolate,
                c"foo".as_ptr(),
            )),
            any_type,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            INSERT_TRANSITION,
        )
        .ToHandleChecked();
        rt::check!(!Map::owns_descriptors(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->owns_descriptors()");
        Expectations::SetElementsKind(expectations, (*this).elements_kind);
        Expectations::ChangeAttributesForAllProperties(expectations, (*this).attributes);
        Map::CopyForPreventExtensions(
            (*this).isolate,
            map,
            (*this).attributes,
            DirectHandle_Symbol::new_Symbol((*this).symbol),
            c"CopyForPreventExtensions".as_ptr(),
            false,
        )
    }
}

pub unsafe fn field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_f6623(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig,
) {
    let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_bea43(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, kDeprecation, update_direction_check::kFwd);
}

pub unsafe fn field_type_tracking_unittest_TestMultiplePrototypeTransitions_TestConfig_Isolate_ptr_TestConfig_ptr_2545_525c3(
    isolate: *mut Isolate,
    config: *mut FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig,
) {
    let value_type = FieldType::Class_DirectHandle_Map(DirectHandle_Map::new_Map(Map::Create(isolate, 0)), isolate);
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Smi(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kConst, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kConst, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
    field_type_tracking_unittest_TestGeneralizeFieldWithSpecialTransition_TestConfig_Isolate_ptr_TestConfig_ptr_CRFTData_ref_CRFTDat_16452(isolate, config, &CRFTData { constness: property_constness::kMutable, representation: Representation::Double(), type_: any_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::HeapObject(), type_: value_type }, &CRFTData { constness: property_constness::kMutable, representation: Representation::Tagged(), type_: any_type }, kFieldOwnerDependency, update_direction_check::kFwd);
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2668,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2668,
            ),
            unique_ptr_a8e8::release({
                *t_4.p() = make_unique_0d8b();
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
    pub prototype_: Handle_JSObject,
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, prototype_: Handle_JSObject::new() };
        let factory = Isolate::factory(isolate);
        this.prototype_ = Factory::NewJSObjectFromMap(
            factory,
            DirectHandle_Map::new_Map(Map::Create(isolate, 0)),
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle_Map, expectations: *mut Expectations) -> Handle_Map {
        rt::large!(update, MapUpdater);
        MapUpdater::ctor(update, (*this).isolate_, map);
        MapUpdater::ApplyPrototypeTransition(update, DirectHandle_JSPrototype::new_JSObject((*this).prototype_))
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2689,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2689,
            ),
            unique_ptr_dcac::release({
                *t_4.p() = make_unique_66e9();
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
    pub prototype_: Handle_JSObject,
}

impl FieldTypeTrackingTest_PrototypeTransitionFromMapNotOwningDescriptor_Test_TestBody_TestConfig {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { isolate_: isolate, prototype_: Handle_JSObject::new() };
        let factory = Isolate::factory(isolate);
        this.prototype_ = Factory::NewJSObjectFromMap(
            factory,
            DirectHandle_Map::new_Map(Map::Create(isolate, 0)),
            allocation_type::kYoung,
            MaybeDirectHandle_AllocationSite::new_NullMaybeHandleType(kNullMaybeHandle),
            new_js_object_type::kMaybeEmbedderFieldsAndNoApiWrapper,
        );
        this
    }

    #[inline]
    pub unsafe fn Transition(this: *mut Self, map: DirectHandle_Map, expectations: *mut Expectations) -> Handle_Map {
        let any_type = FieldType::Any_Isolate_ptr((*this).isolate_);
        // Add one more transition to |map| in order to prevent descriptors
        // ownership.
        if Map::owns_descriptors(map.op_arrow().op_arrow().op_arrow()) {
            Map::CopyWithField(
                (*this).isolate_,
                map,
                DirectHandle_Name::new_String_(v8_TestWithIsolate::MakeString_Isolate_ptr(
                    (*this).isolate_,
                    c"foo".as_ptr(),
                )),
                any_type,
                NONE,
                property_constness::kMutable,
                Representation::Smi(),
                INSERT_TRANSITION,
            )
            .ToHandleChecked();
        }
        rt::check!(!Map::owns_descriptors(map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map->owns_descriptors()");
        rt::large!(update, MapUpdater);
        MapUpdater::ctor(update, (*this).isolate_, map);
        MapUpdater::ApplyPrototypeTransition(update, DirectHandle_JSPrototype::new_JSObject((*this).prototype_))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToDataFieldOperator {
    pub constness_: PropertyConstness,
    pub representation_: Representation,
    pub attributes_: PropertyAttributes,
    pub heap_type_: DirectHandle_FieldType,
    pub value_: DirectHandle_Object,
}

impl TransitionToDataFieldOperator {
    #[inline]
    pub unsafe fn new(
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle_FieldType,
        value: DirectHandle_Object,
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
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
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
    pub value_: Handle_JSFunction,
}

impl TransitionToDataConstantOperator {
    #[inline]
    pub unsafe fn new(value: Handle_JSFunction, attributes: PropertyAttributes) -> Self {
        Self { attributes_: attributes, value_: value }
    }

    #[inline]
    pub unsafe fn DoTransition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        Expectations::TransitionToDataConstant(
            expectations,
            map,
            (*this).attributes_,
            DirectHandle_JSFunction::new_JSFunction((*this).value_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionToAccessorConstantOperator {
    pub attributes_: PropertyAttributes,
    pub pair_: Handle_AccessorPair,
}

impl TransitionToAccessorConstantOperator {
    #[inline]
    pub unsafe fn new(pair: Handle_AccessorPair, attributes: PropertyAttributes) -> Self {
        Self { attributes_: attributes, pair_: pair }
    }

    #[inline]
    pub unsafe fn DoTransition(
        this: *mut Self,
        expectations: *mut Expectations,
        map: DirectHandle_Map,
    ) -> DirectHandle_Map {
        Expectations::TransitionToAccessorConstant(
            expectations,
            map,
            (*this).attributes_,
            DirectHandle_AccessorPair::new_AccessorPair((*this).pair_),
        )
    }
}

// Checks that field generalization happened.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldGeneralizationChecker {
    pub descriptor_: i32,
    pub constness_: PropertyConstness,
    pub representation_: Representation,
    pub attributes_: PropertyAttributes,
    pub heap_type_: DirectHandle_FieldType,
}

impl FieldGeneralizationChecker {
    #[inline]
    pub unsafe fn new(
        descriptor: i32,
        constness: PropertyConstness,
        representation: Representation,
        heap_type: DirectHandle_FieldType,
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
        map1: DirectHandle_Map,
        map2: DirectHandle_Map,
    ) {
        rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
        rt::check!(Map::is_deprecated(map1.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"map1->is_deprecated()");
        let _cmp = CmpNEImpl_Tagged_Map_ref_Tagged_Map_ref(map1.op_deref(), map2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map1 != *map2");
        let updated_map = Map::Update(isolate, map1);
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map2.op_deref(), updated_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map2 == *updated_map");
        CheckMigrationTarget(isolate, map1.op_deref(), updated_map.op_deref());
        Expectations::SetDataField_PropertyAttributes(
            expectations,
            (*this).descriptor_,
            (*this).attributes_,
            (*this).constness_,
            (*this).representation_,
            (*this).heap_type_,
        );
        rt::check!(Expectations::Check(expectations, map2.op_deref()), V8_Fatal, c"expectations->Check(*map2)");
    }
}

// Checks that existing transition was taken as is.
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
        map1: DirectHandle_Map,
        map2: DirectHandle_Map,
    ) {
        rt::check!(!Map::is_deprecated(map2.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"!map2->is_deprecated()");
        let _cmp = CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(map1.op_deref(), map2.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*map1 == *map2");
        rt::check!(Expectations::Check(expectations, map2.op_deref()), V8_Fatal, c"expectations->Check(*map2)");
    }
}

// This test transitions to various property types under different
// circumstances.
// Plan:
// 1) create a |map| with p0..p3 properties.
// 2) create |map1| by adding "p4" to |map0|.
// 3) create |map2| by transition to "p4" from |map0|.
//
//                       + - p4B: |map2|
//                       |
//  {} - p0 - p1 - pA - p3: |map|
//                       |
//                       + - p4A: |map1|
//
// where "p4A" and "p4B" differ only in the attributes.
//
pub unsafe fn TestTransitionTo_ddb2(
    isolate: *mut Isolate,
    transition_op1: *mut TransitionToAccessorConstantOperator,
    transition_op2: *mut TransitionToAccessorConstantOperator,
    checker: *mut SameMapChecker,
) {
    let any_type = FieldType::Any_Isolate_ptr(isolate);
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = TransitionToAccessorConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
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
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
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
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataConstantOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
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
    rt::large!(expectations, Expectations);
    Expectations::ctor(expectations, isolate);
    // Create a map, add required properties to it and initialize expectations.
    let initial_map = DirectHandle_Map::new_Map(Map::Create(isolate, 0));
    let mut map = initial_map;
    for _ in 0..kPropCount - 1 {
        map = DirectHandle_Map::new_Map(Expectations::AddDataField(
            expectations,
            map,
            NONE,
            property_constness::kMutable,
            Representation::Smi(),
            any_type,
        ));
    }
    rt::check!(Expectations::Check(expectations, map.op_deref()), V8_Fatal, c"expectations.Check(*map)");
    let mut expectations1 = *expectations;
    let map1 = TransitionToDataFieldOperator::DoTransition(transition_op1, &raw mut expectations1, map);
    rt::check!(Expectations::Check(&raw const expectations1, map1.op_deref()), V8_Fatal, c"expectations1.Check(*map1)");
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let value1 = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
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
        let value2 = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            0.0,
        ));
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2920,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2920,
            ),
            __Cr_unique_ptr_5317_15317::release({
                *t_4.p() = make_unique_1668();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let js_func = Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                factory as *mut FactoryBase_Factory,
            )),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2939,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2939,
            ),
            unique_ptr_2b2e::release({
                *t_4.p() = make_unique_12ef();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let name = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
            factory as *mut FactoryBase_Factory,
        ));
        let sloppy_map = DirectHandle_Map::new_Map(Map::CopyInitialMap(
            isolate,
            DirectHandle_Map::new_Map(Isolate::function_map(isolate)),
        ));
        let info = DirectHandle_SharedFunctionInfo::new_SharedFunctionInfo(Factory::NewSharedFunctionInfoForBuiltin(
            factory,
            MaybeDirectHandle_String_::new_String__DirectHandle_String_(name),
            builtin::Illegal,
            0,
            kDontAdapt,
            function_kind::kNormalFunction,
        ));
        rt::check!(Map::is_stable(sloppy_map.op_arrow().op_arrow().op_arrow()), V8_Fatal, c"sloppy_map->is_stable()");
        let js_func1: Handle_JSFunction = {
            let mut t_1 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_1,
                isolate,
                info,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(&raw mut t_1, sloppy_map))
        };
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let js_func2: Handle_JSFunction = {
            let mut t_2 = rt::room!(Factory_JSFunctionBuilder);
            Factory_JSFunctionBuilder::ctor(
                &raw mut t_2,
                isolate,
                info,
                DirectHandle_Context::new_NativeContext(Isolate::native_context(isolate)),
            );
            Factory_JSFunctionBuilder::Build(Factory_JSFunctionBuilder::set_map(&raw mut t_2, sloppy_map))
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2951,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2951,
            ),
            unique_ptr_8b52::release({
                *t_4.p() = make_unique_ffae();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let factory = Isolate::factory(isolate);
        let any_type = FieldType::Any_Isolate_ptr(isolate);
        let js_func1 = Factory::NewFunctionForTesting(
            factory,
            DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                factory as *mut FactoryBase_Factory,
            )),
        );
        let mut transition_op1 = TransitionToDataConstantOperator::new(js_func1, NONE);
        let value2 = DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::NewHeapNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            0.0,
        ));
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2979,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2979,
            ),
            unique_ptr_0e7a::release({
                *t_4.p() = make_unique_0241();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    2998,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                2998,
            ),
            unique_ptr_7066::release({
                *t_4.p() = make_unique_da83();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_TransitionAccessorConstantToSameAccessorConstant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        let mut mhn = FactoryBase_Factory::NewHeapNumberFromBits_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            kHoleNanInt64,
        );
        let _cmp = CmpEQImpl_usize_usize(kHoleNanInt64, HeapNumber::value_as_bits(mhn.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        mhn = FactoryBase_Factory::NewHeapNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, 0.0);
        let _cmp = CmpEQImpl_usize_usize(0, HeapNumber::value_as_bits(mhn.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"uint64_t{0} == mhn->value_as_bits()");
        HeapNumber::set_value_as_bits(mhn.op_arrow().op_arrow(), kHoleNanInt64);
        let _cmp = CmpEQImpl_usize_usize(kHoleNanInt64, HeapNumber::value_as_bits(mhn.op_arrow().op_arrow()));
        rt::check!(_cmp, V8_Fatal, c"kHoleNanInt64 == mhn->value_as_bits()");
        // Ensure that new storage for uninitialized value or mutable heap number
        // with uninitialized sentinel (kHoleNanInt64) is a mutable heap number
        // with uninitialized sentinel.
        let mut obj = DirectHandle_Object::new_202c(Object::NewStorageFor(
            isolate,
            Handle_fe3d::new_UninitializedHole(FactoryBase_Factory::uninitialized_value(
                Isolate::factory(isolate) as *mut FactoryBase_Factory
            )),
            Representation::Double(),
        ));
        rt::check!(IsUninitializedHeapNumber(obj.op_deref()), V8_Fatal, c"IsUninitializedHeapNumber(*obj)");
        obj = DirectHandle_Object::new_202c(Object::NewStorageFor(
            isolate,
            Handle_fe3d::new_HeapNumber(mhn),
            Representation::Double(),
        ));
        rt::check!(IsHeapNumber(obj.op_deref()), V8_Fatal, c"IsHeapNumber(*obj)");
        let _cmp = CmpEQImpl_usize_usize(
            kHoleNanInt64,
            HeapNumber::value_as_bits(
                Cast_HeapNumber_Object_Tagged(obj.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow(),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3011,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3011,
            ),
            unique_ptr_3224::release({
                *t_4.p() = make_unique_e11e();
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
        let mut allow_natives_syntax = rt::room!(FlagScope_bool);
        FlagScope_bool::ctor(&raw mut allow_natives_syntax, &raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _allow_natives_syntax = rt::guard(&raw mut allow_natives_syntax);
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3036,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3036,
            ),
            unique_ptr_2e00::release({
                *t_4.p() = make_unique_bfd9();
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3049,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3049,
            ),
            __Cr_unique_ptr_c341_7c341::release({
                *t_4.p() = make_unique_293d();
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3064,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3064,
            ),
            __Cr_unique_ptr_5561_25561::release({
                *t_4.p() = __Cr_make_unique_d072_712_fd072();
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3075,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3075,
            ),
            unique_ptr_4bf5::release({
                *t_4.p() = make_unique_0eac();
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
        let isolate = v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate);
        rt::check!(
            IsNormalizedMapCache(Context::normalized_map_cache(
                Isolate::native_context(isolate).op_arrow().op_arrow() as *const Context
            )),
            V8_Fatal,
            c"IsNormalizedMapCache(isolate->native_context()->normalized_map_cache())"
        );
        let base_map = DirectHandle_Map::new_Map(Map::Create(isolate, 4));
        let existing_normalized_map = DirectHandle_Map::new_Map(Map::Normalize(
            isolate,
            base_map,
            CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_ExistingMap".as_ptr(),
        ));
        Map::set_is_migration_target(existing_normalized_map.op_arrow().op_arrow().op_arrow(), true);
        rt::check!(
            !Map::is_migration_target(base_map.op_arrow().op_arrow().op_arrow()),
            V8_Fatal,
            c"!base_map->is_migration_target()"
        );
        let new_normalized_map = DirectHandle_Map::new_Map(Map::Normalize(
            isolate,
            base_map,
            CLEAR_INOBJECT_PROPERTIES,
            c"Test_NormalizeToMigrationTarget_NewMap".as_ptr(),
        ));
        let _cmp =
            CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(existing_normalized_map.op_deref(), new_normalized_map.op_deref());
        rt::check!(_cmp, V8_Fatal, c"*existing_normalized_map == *new_normalized_map");
        rt::check!(
            Map::is_migration_target(new_normalized_map.op_arrow().op_arrow().op_arrow()),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3086,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3086,
            ),
            unique_ptr_647e::release({
                *t_4.p() = make_unique_5f40();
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
            let most_generic_rep: Representation = from.MostGenericInPlaceChange();
            rt::check!(
                from.CanBeInPlaceChangedTo(most_generic_rep),
                V8_Fatal,
                c"from.CanBeInPlaceChangedTo(most_generic_rep)"
            );
            let mut might_be_deprecated: bool = false;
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3109,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3109,
            ),
            unique_ptr_6226::release({
                *t_4.p() = make_unique_9053();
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
        let factory = Isolate::factory(v8_TestWithIsolate::i_isolate(this as *const v8_TestWithIsolate));
        let smi_value = DirectHandle_Smi::new_Smi(Factory::last_script_id(factory));
        let double_value = DirectHandle_HeapNumber::new_HeapNumber(FactoryBase_Factory::nan_value(
            factory as *mut FactoryBase_Factory,
        ));
        let heapobject_value = DirectHandle_OrderedHashMap::new_OrderedHashMap(
            FactoryBase_Factory::empty_ordered_hash_map(factory as *mut FactoryBase_Factory),
        );
        let rep_smi = Representation::Smi();
        let rep_double = Representation::Double();
        let rep_heapobject = Representation::HeapObject();
        let rep_tagged = Representation::Tagged();
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base), rep_smi, true),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == Object::FitsRepresentation(*smi_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base), rep_smi, true),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_smi, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_double,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_double, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_double,
                false,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_double, false) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == Object::FitsRepresentation(*smi_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_heapobject,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_heapobject, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == Object::FitsRepresentation(*smi_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(smi_value.op_deref().base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*smi_value, rep_tagged, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_smi,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == Object::FitsRepresentation(*double_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_smi,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_smi, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_double,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == Object::FitsRepresentation(*double_value, rep_double, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_double,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_double, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == Object::FitsRepresentation(*double_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_heapobject, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == Object::FitsRepresentation(*double_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(double_value.op_deref().base.base),
                rep_tagged,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*double_value, rep_tagged, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_smi,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_smi,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == Object::FitsRepresentation(*heapobject_value, rep_smi, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_smi,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_smi, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_double,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_double,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == Object::FitsRepresentation(*heapobject_value, rep_double, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_double,
                true,
            ),
            false,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_double, true) == false");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_heapobject,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_heapobject,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == Object::FitsRepresentation(*heapobject_value, rep_heapobject, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_heapobject,
                true,
            ),
            true,
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_heapobject, true) == true");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_tagged,
                true,
            ),
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
                rep_tagged,
                false,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"Object::FitsRepresentation(*heapobject_value, rep_tagged, true) == Object::FitsRepresentation(*heapobject_value, rep_tagged, false)");
        let _cmp = CmpEQImpl_bool_bool(
            Object::FitsRepresentation(
                Tagged_Object::new_TaggedImpl_1_usize(heapobject_value.op_deref().base.base),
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
        string::ctor_0(t_1.p(), c"FieldTypeTrackingTest".as_ptr(), rt::zeroed!(allocator_i8));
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
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    3139,
                );
                t_2.live()
            },
            GetTypeId_FieldTypeTrackingTest(),
            SuiteApiResolver_FieldTypeTrackingTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            SuiteApiResolver_FieldTypeTrackingTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/objects/field-type-tracking-unittest.cc".as_ptr(),
                3139,
            ),
            unique_ptr_80b0::release({
                *t_4.p() = make_unique_8c18();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FieldTypeTrackingTest_CheckFitsRepresentationPredicate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FieldTypeTrackingTest::dtor(this as *mut FieldTypeTrackingTest); }
}
