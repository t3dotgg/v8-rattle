// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/option-utils.cc, src/objects/option-utils.h

use crate::include::v8_maybe::{
    Maybe, Maybe_string_view, Nothing_ArithmeticOverflow, Nothing_Disambiguation, Nothing_DisplayCalendar,
    Nothing_DisplayOffset, Nothing_DisplayTimeZone, Nothing_OffsetDisambiguation, Nothing_RoundingMode,
    Nothing_TransitionDirection, Nothing_optional_Value, Nothing_string_view, kNullMaybe, v8_Just_T_140_d378b,
    v8_Just_T_148_b0ff5, v8_Nothing_135_38e2d, v8_Nothing_135_f3b17,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_string_view, optional_string_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::span::{__Cr_span_af3c9, span_const_optional_Value, span_const_string_view};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::temporal_rs_ArithmeticOverflow;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::temporal_rs_Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::temporal_rs_DisplayCalendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::temporal_rs_DisplayOffset;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::temporal_rs_DisplayTimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::temporal_rs_OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::temporal_rs_RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::temporal_rs_TransitionDirection;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Number};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::FastD2I;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_date_time_format::FormatMatcherOption;
use crate::src::objects::js_number_format::UseGrouping;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{IsNaN, Object};
use crate::src::objects::oddball_predicates::{IsTrue, IsUndefined};
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;

/// https://tc39.es/ecma262/#sec-getoptionsobject
/// https://tc39.es/ecma402/#sec-getoptionsobject
pub unsafe fn GetOptionsObject(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if IsUndefined(options.internal_op_deref_const_1a7e3()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::<JSReceiver>::new_T_263::<JSObject>(Factory::NewJSObjectWithNullProto(
            Isolate::factory(isolate),
        ));
    }
    // 2. If Type(options) is Object, then
    if IsJSReceiver(options.internal_op_deref_const_1a7e3()) {
        // a. Return options.
        return MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(internal_Cast_T_SourceLocation_520_cef79::<
            Object,
            JSReceiver,
        >(
            options, SourceLocation::CurrentIfDebug()
        ));
    }
    // 3. Throw a TypeError exception.
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate_2), message_template::kInvalidArgument)
                .internal_op_deref_const_a21ff()
                .base
                .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe)
}

/// https://tc39.es/ecma402/#sec-coerceoptionstoobject
pub unsafe fn CoerceOptionsToObject(
    isolate: *mut Isolate,
    mut options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if IsUndefined(options.internal_op_deref_const_1a7e3()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::<JSReceiver>::new_T_263::<JSObject>(Factory::NewJSObjectWithNullProto(
            Isolate::factory(isolate),
        ));
    }
    // 2. Return ? ToObject(options).
    if !Object::ToObject_Object_DirectHandle(isolate, options, method_name)
        .internal_To_T_const_289_76f8d::<Object>(&raw mut options)
    {
        return MaybeDirectHandle::<JSReceiver>::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle::<JSReceiver>::new_T_259::<JSReceiver>(internal_Cast_T_SourceLocation_520_cef79::<
        Object,
        JSReceiver,
    >(options, SourceLocation::CurrentIfDebug()))
}

pub unsafe fn GetStringOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    result: *mut DirectHandle<String_>,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(options),
        DirectHandle::<Name>::new_T_669::<String_>(property),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_148_b0ff5::<bool>(false);
    }
    // 2. c. Let value be ? ToString(value).
    let mut value_str = DirectHandle::<String_>::new();
    if !Object::ToString_Object_DirectHandle(isolate, value).internal_To_T_const_289_0bbc7(&raw mut value_str) {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // 2. d. if values is not undefined, then
    // Skip: this overload is only for when values is undefined

    // 2. e. return value
    *result = value_str;
    v8_Just_T_148_b0ff5::<bool>(true)
}

pub unsafe fn GetBoolOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    result: *mut bool,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(options),
        DirectHandle::<Name>::new_T_669::<String_>(property),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
    }
    // 2. If value is not undefined, then
    if !IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // 2. b. i. Let value be ToBoolean(value).
        *result = Object::BooleanValue::<Isolate>(value.internal_op_deref_const_1a7e3(), isolate);
        // 2. e. return value
        return v8_Just_T_148_b0ff5::<bool>(true);
    }
    v8_Just_T_148_b0ff5::<bool>(false)
}

/// https://tc39.es/ecma402/#sec-defaultnumberoption
pub unsafe fn DefaultNumberOption(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    min: i32,
    max: i32,
    fallback: i32,
    property: DirectHandle<String_>,
) -> Maybe<i32> {
    // 2. Else, return fallback.
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_140_d378b::<i32>(fallback);
    }
    // 1. If value is not undefined, then
    // a. Let value be ? ToNumber(value).
    let mut value_num = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_0bbc7(&raw mut value_num) {
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    // b. If value is NaN or less than minimum or greater than maximum, throw a
    // RangeError exception.
    if IsNaN(value_num.internal_op_deref_const_8c205().base)
        || Object::NumberValue_Tagged_Number(value_num.internal_op_deref_const_8c205()) < min as f64
        || Object::NumberValue_Tagged_Number(value_num.internal_op_deref_const_8c205()) > max as f64
    {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_42837::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kPropertyValueOutOfRange,
                    property,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    // The max and min arguments are integers and the above check makes
    // sure that we are within the integer range making this double to
    // int conversion safe.
    //
    // c. Return floor(value).
    v8_Just_T_148_b0ff5::<i32>(FastD2I(rt::math::floor(Object::NumberValue_Tagged_Number(
        value_num.internal_op_deref_const_8c205(),
    ))))
}

/// https://tc39.es/ecma402/#sec-getnumberoption
pub unsafe fn GetNumberOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    min: i32,
    max: i32,
    fallback: i32,
) -> Maybe<i32> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle::<Name>::new_T_669::<String_>(property),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    // Return ? DefaultNumberOption(value, minimum, maximum, fallback).
    DefaultNumberOption(isolate, value, min, max, fallback, property)
}

/// https://tc39.es/ecma262/#sec-getoption while type is "number"
pub unsafe fn GetNumberOptionAsDouble(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    default_value: f64,
) -> Maybe<f64> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle::<Name>::new_T_669::<String_>(property),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 2. If value is undefined, then
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        // b. Return default.
        return v8_Just_T_140_d378b::<f64>(default_value);
    }
    // 4. Else if type is "number", then
    // a. Set value to ? ToNumber(value).
    let mut value_num = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_0bbc7(&raw mut value_num) {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // b. If value is NaN, throw a RangeError exception.
    if IsNaN(value_num.internal_op_deref_const_8c205().base) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_42837::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kPropertyValueOutOfRange,
                    property,
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 7. Return value.
    v8_Just_T_148_b0ff5::<f64>(Object::NumberValue_Tagged_Number(value_num.internal_op_deref_const_8c205()))
}

/// ECMA402 9.2.10. GetOption( options, property, type, values, fallback)
/// https://tc39.es/ecma402/#sec-getoption and
/// https://tc39.es/proposal-temporal/#sec-getoption
///
/// This is specialized for the case when type is string, and when you are
/// passing in a list of values to match against. If you just wish to get the
/// string, use the overload above. This function expects a list of
/// `enum_values`, which it will return on matching the corresponding
/// (index-wise) str_values entry, which is useful when trying to match against
/// an options list. If you do not need a particular enum but still wish to match
/// against a list of values, just pass in str_values twice.
///
/// The enum in the enum_values is the corresponding value to the strings
/// in the str_values. If the option does not contains name,
/// default_value will be return. If default_value is not set, fallback
/// is treated as REQUIRED and this will error when a value cannot be matched.
pub unsafe fn GetStringOption_span_const_string_view(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<i32, *const i32>,
    mut default_value: __Cr_optional_15d95<i32>,
) -> Maybe<i32> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_38e2d();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<i32>(*enum_values.__Cr_op_index_usize_const_0f167(i));
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<i32>(*__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_135_38e2d()
}

pub unsafe fn GetStringOption_optional_Value(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_optional_Value,
    mut default_value: __Cr_optional_15d95<__Cr_optional_15d95<u32>>,
) -> Maybe<__Cr_optional_15d95<u32>> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_optional_Value();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<__Cr_optional_15d95<u32>>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<__Cr_optional_15d95<u32>>(
            *__Cr_optional_15d95::<__Cr_optional_15d95<u32>>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_optional_Value()
}

pub unsafe fn GetStringOption_string_view(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_string_view,
    mut default_value: optional_string_view,
) -> Maybe_string_view {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_string_view();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<basic_string_view<i8, char_traits_i8>>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(
        &raw const default_value.base.base.base.base.base,
    ) {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<basic_string_view<i8, char_traits_i8>>(*optional_string_view::__Cr_value_8f9cf(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_string_view()
}

pub unsafe fn GetStringOption_ArithmeticOverflow(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_ArithmeticOverflow, *const temporal_rs_ArithmeticOverflow>,
    mut default_value: __Cr_optional_15d95<temporal_rs_ArithmeticOverflow>,
) -> Maybe<temporal_rs_ArithmeticOverflow> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_ArithmeticOverflow();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_ArithmeticOverflow>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_ArithmeticOverflow>(*__Cr_optional_15d95::<
            temporal_rs_ArithmeticOverflow,
        >::__Cr_value_f7c19(
            &raw mut default_value
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_ArithmeticOverflow()
}

pub unsafe fn GetStringOption_Disambiguation(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_Disambiguation, *const temporal_rs_Disambiguation>,
    mut default_value: __Cr_optional_15d95<temporal_rs_Disambiguation>,
) -> Maybe<temporal_rs_Disambiguation> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_Disambiguation();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_Disambiguation>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_Disambiguation>(
            *__Cr_optional_15d95::<temporal_rs_Disambiguation>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Disambiguation()
}

pub unsafe fn GetStringOption_DisplayCalendar(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_DisplayCalendar, *const temporal_rs_DisplayCalendar>,
    mut default_value: __Cr_optional_15d95<temporal_rs_DisplayCalendar>,
) -> Maybe<temporal_rs_DisplayCalendar> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_DisplayCalendar();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_DisplayCalendar>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_DisplayCalendar>(
            *__Cr_optional_15d95::<temporal_rs_DisplayCalendar>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_DisplayCalendar()
}

pub unsafe fn GetStringOption_DisplayOffset(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_DisplayOffset, *const temporal_rs_DisplayOffset>,
    mut default_value: __Cr_optional_15d95<temporal_rs_DisplayOffset>,
) -> Maybe<temporal_rs_DisplayOffset> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_DisplayOffset();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_DisplayOffset>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_DisplayOffset>(
            *__Cr_optional_15d95::<temporal_rs_DisplayOffset>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_DisplayOffset()
}

pub unsafe fn GetStringOption_DisplayTimeZone(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_DisplayTimeZone, *const temporal_rs_DisplayTimeZone>,
    mut default_value: __Cr_optional_15d95<temporal_rs_DisplayTimeZone>,
) -> Maybe<temporal_rs_DisplayTimeZone> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_DisplayTimeZone();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_DisplayTimeZone>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_DisplayTimeZone>(
            *__Cr_optional_15d95::<temporal_rs_DisplayTimeZone>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_DisplayTimeZone()
}

pub unsafe fn GetStringOption_OffsetDisambiguation(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_OffsetDisambiguation, *const temporal_rs_OffsetDisambiguation>,
    mut default_value: __Cr_optional_15d95<temporal_rs_OffsetDisambiguation>,
) -> Maybe<temporal_rs_OffsetDisambiguation> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_OffsetDisambiguation();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_OffsetDisambiguation>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_OffsetDisambiguation>(*__Cr_optional_15d95::<
            temporal_rs_OffsetDisambiguation,
        >::__Cr_value_f7c19(
            &raw mut default_value
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_OffsetDisambiguation()
}

pub unsafe fn GetStringOption_RoundingMode(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_RoundingMode, *const temporal_rs_RoundingMode>,
    mut default_value: __Cr_optional_15d95<temporal_rs_RoundingMode>,
) -> Maybe<temporal_rs_RoundingMode> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_RoundingMode();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_RoundingMode>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_RoundingMode>(
            *__Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_value_f7c19(&raw mut default_value),
        );
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_RoundingMode()
}

pub unsafe fn GetStringOption_TransitionDirection(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<temporal_rs_TransitionDirection, *const temporal_rs_TransitionDirection>,
    mut default_value: __Cr_optional_15d95<temporal_rs_TransitionDirection>,
) -> Maybe<temporal_rs_TransitionDirection> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return Nothing_TransitionDirection();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<temporal_rs_TransitionDirection>(
                    *enum_values.__Cr_op_index_usize_const_0f167(i),
                );
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<temporal_rs_TransitionDirection>(*__Cr_optional_15d95::<
            temporal_rs_TransitionDirection,
        >::__Cr_value_f7c19(
            &raw mut default_value
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_TransitionDirection()
}

pub unsafe fn GetStringOption_FormatMatcherOption(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String_>,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<u32, *const u32>,
    mut default_value: __Cr_optional_15d95<u32>,
) -> Maybe<u32> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String_>::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.v8_IsEmpty_const_ccf13() {
        return v8_Nothing_135_f3b17();
    }
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::v8_FromJust_const_fc48b(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0(
                found_string.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                *str_values.__Cr_op_index_usize_const_0f167(i),
                isolate,
            ) {
                return v8_Just_T_140_d378b::<FormatMatcherOption>(*enum_values.__Cr_op_index_usize_const_0f167(i));
            }
        }
    } else if default_value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_T_140_d378b::<FormatMatcherOption>(*__Cr_optional_15d95::<u32>::__Cr_value_f7c19(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_undefined_string_21d3e(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            method_name,
            allocation_type::kYoung,
        ),
    );
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_135_f3b17()
}

/// A helper template to get string from option into a enum.
/// The enum in the enum_values is the corresponding value to the strings
/// in the str_values. If the option does not contains name,
/// default_value will be return.
pub unsafe fn GetStringOrBooleanOption_UseGrouping(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: *const i8,
    method: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_af3c9<i32, *const i32>,
    true_value: UseGrouping,
    false_value: UseGrouping,
    fallback_value: UseGrouping,
) -> Maybe<i32> {
    let factory = Isolate::factory(isolate);
    let property_str = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            factory as *mut FactoryBase<Factory>,
            property,
            allocation_type::kYoung,
        ),
    );
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle::<JSAny>::new_T_669::<JSReceiver>(options),
        DirectHandle::<Name>::new_T_669::<String_>(property_str),
    )
    .internal_To_T_const_85_50569(&raw mut value)
    {
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    // 2. If value is undefined, then return fallback.
    if IsUndefined(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_140_d378b::<UseGrouping>(fallback_value);
    }
    // 3. If value is true, then return trueValue.
    if IsTrue(value.internal_op_deref_const_1a7e3()) {
        return v8_Just_T_140_d378b::<UseGrouping>(true_value);
    }
    // 4. Let valueBoolean be ToBoolean(value).
    let valueBoolean = Object::BooleanValue::<Isolate>(value.internal_op_deref_const_1a7e3(), isolate);
    // 5. If valueBoolean is false, then return valueBoolean.
    if !valueBoolean {
        return v8_Just_T_140_d378b::<UseGrouping>(false_value);
    }
    let mut value_str = DirectHandle::<String_>::new();
    // 6. Let value be ? ToString(value).
    if !Object::ToString_Object_DirectHandle(isolate, value).internal_To_T_const_289_0bbc7(&raw mut value_str) {
        return Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe);
    }
    // 7. If value is *"true"* or *"false"*, return _fallback_.
    if String_::Equals_Isolate_ptr(
        isolate,
        value_str,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_true_string_f8266(factory as *mut FactoryBase<Factory>),
        ),
    ) || String_::Equals_Isolate_ptr(
        isolate,
        value_str,
        DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
            FactoryBase::<Factory>::internal_false_string_6386e(factory as *mut FactoryBase<Factory>),
        ),
    ) {
        return v8_Just_T_140_d378b::<UseGrouping>(fallback_value);
    }
    // 8. If values does not contain an element equal to _value_, throw a
    // *RangeError* exception.
    // 9. Return value.
    for i in 0..str_values.size() {
        if String_::IsEqualTo_0(
            value_str.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            *str_values.__Cr_op_index_usize_const_0f167(i),
            isolate,
        ) {
            return v8_Just_T_140_d378b::<UseGrouping>(*enum_values.__Cr_op_index_usize_const_0f167(i));
        }
    }
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_76d3(
                Isolate::factory(isolate_2),
                message_template::kValueOutOfRange,
                value,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    factory as *mut FactoryBase<Factory>,
                    method,
                    allocation_type::kYoung,
                ),
                property_str,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Maybe::<i32>::v8_new_NullMaybeType_bc55d(kNullMaybe)
}
