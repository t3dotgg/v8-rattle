// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/option-utils.cc, src/objects/option-utils.h

use crate::include::v8_maybe::{
    Just_ArithmeticOverflow, Just_CaseFirst, Just_CompactDisplay, Just_CurrencyDisplay, Just_CurrencySign,
    Just_DateTimeStyle, Just_Disambiguation, Just_Display, Just_DisplayCalendar, Just_DisplayOffset,
    Just_DisplayTimeZone, Just_Fallback, Just_FieldStyle, Just_FormatMatcherOption, Just_Granularity, Just_HourCycle,
    Just_LanguageDisplay, Just_MatcherOption, Just_Notation, Just_Numeric, Just_OffsetDisambiguation,
    Just_RoundingPriority, Just_Sensitivity, Just_SignDisplay, Just_TrailingZeroDisplay, Just_TransitionDirection,
    Just_UnitDisplay, Just_Usage, Just_UseGrouping, Just_bool_148, Just_f64, Just_f64_148, Just_i32, Just_i32_148,
    Just_optional_Value, Just_string_view, Maybe_ArithmeticOverflow, Maybe_CaseFirst, Maybe_CompactDisplay,
    Maybe_CurrencyDisplay, Maybe_CurrencySign, Maybe_DateTimeStyle, Maybe_Disambiguation, Maybe_Display,
    Maybe_DisplayCalendar, Maybe_DisplayOffset, Maybe_DisplayTimeZone, Maybe_Fallback, Maybe_FieldStyle,
    Maybe_FormatMatcherOption, Maybe_Granularity, Maybe_HourCycle, Maybe_LanguageDisplay, Maybe_MatcherOption,
    Maybe_Notation, Maybe_Numeric, Maybe_OffsetDisambiguation, Maybe_RoundingPriority, Maybe_Sensitivity,
    Maybe_SignDisplay, Maybe_TrailingZeroDisplay, Maybe_TransitionDirection, Maybe_UnitDisplay, Maybe_Usage,
    Maybe_UseGrouping, Maybe_bool, Maybe_f64, Maybe_i32, Maybe_optional_Value, Maybe_string_view,
    Nothing_ArithmeticOverflow, Nothing_CaseFirst, Nothing_CompactDisplay, Nothing_CurrencyDisplay,
    Nothing_CurrencySign, Nothing_DateTimeStyle, Nothing_Disambiguation, Nothing_Display, Nothing_DisplayCalendar,
    Nothing_DisplayOffset, Nothing_DisplayTimeZone, Nothing_Fallback, Nothing_FieldStyle, Nothing_FormatMatcherOption,
    Nothing_Granularity, Nothing_HourCycle, Nothing_LanguageDisplay, Nothing_MatcherOption, Nothing_Notation,
    Nothing_Numeric, Nothing_OffsetDisambiguation, Nothing_RoundingPriority, Nothing_Sensitivity, Nothing_SignDisplay,
    Nothing_TrailingZeroDisplay, Nothing_TransitionDirection, Nothing_UnitDisplay, Nothing_Usage,
    Nothing_optional_Value, Nothing_string_view, kNullMaybe, v8_Just_RoundingMode_RoundingMode_ref_140_72b32,
    v8_Just_RoundingMode_RoundingMode_ref_140_b6653, v8_Just_Style_Style_ref_140_13c25,
    v8_Just_Style_Style_ref_140_196a5, v8_Just_Style_Style_ref_140_3f2e2, v8_Just_Style_Style_ref_140_490e7,
    v8_Just_Style_Style_ref_140_4ce8b, v8_Just_Type_Type_ref_140_1e0b5, v8_Just_Type_Type_ref_140_1eb3b,
    v8_Just_Type_Type_ref_140_41635, v8_Just_Type_Type_ref_140_6f793, v8_Maybe_RoundingMode_3f581,
    v8_Maybe_RoundingMode_cbc18, v8_Maybe_Style_09df2, v8_Maybe_Style_0ac02, v8_Maybe_Style_4ebe4,
    v8_Maybe_Style_6c9a7, v8_Maybe_Style_93f63, v8_Maybe_Type_49f0e, v8_Maybe_Type_7f300, v8_Maybe_Type_9cb81,
    v8_Maybe_Type_a4402, v8_Nothing_RoundingMode_135_11dd7, v8_Nothing_RoundingMode_135_3ff62,
    v8_Nothing_Style_135_1b2b5, v8_Nothing_Style_135_30e89, v8_Nothing_Style_135_82fb8, v8_Nothing_Style_135_f9f23,
    v8_Nothing_Style_135_fad61, v8_Nothing_Type_135_7bf8a, v8_Nothing_Type_135_83acc, v8_Nothing_Type_135_92293,
    v8_Nothing_Type_135_ace51,
};
use crate::include::v8_source_location::SourceLocation;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_RoundingMode_36518, __Cr_optional_RoundingMode_e512e, __Cr_optional_Style_044c5,
    __Cr_optional_Style_37603, __Cr_optional_Style_37929, __Cr_optional_Style_4e55c, __Cr_optional_Style_55b45,
    __Cr_optional_Type_0495f, __Cr_optional_Type_13f6f, __Cr_optional_Type_513de, __Cr_optional_Type_6390d,
    __optional_storage_base_string_view, optional_ArithmeticOverflow, optional_CaseFirst, optional_CompactDisplay,
    optional_CurrencyDisplay, optional_CurrencySign, optional_DateTimeStyle, optional_Disambiguation, optional_Display,
    optional_DisplayCalendar, optional_DisplayOffset, optional_DisplayTimeZone, optional_Fallback, optional_FieldStyle,
    optional_FormatMatcherOption, optional_Granularity, optional_HourCycle, optional_LanguageDisplay,
    optional_MatcherOption, optional_Notation, optional_Numeric, optional_OffsetDisambiguation,
    optional_RoundingPriority, optional_Sensitivity, optional_SignDisplay, optional_TrailingZeroDisplay,
    optional_TransitionDirection, optional_UnitDisplay, optional_Usage, optional_optional_Value, optional_string_view,
};
use crate::src::copies::lib::span::{
    __Cr_span_const_RoundingMode_0e729, __Cr_span_const_RoundingMode_86801, __Cr_span_const_Style_6c534,
    __Cr_span_const_Style_714cc, __Cr_span_const_Style_90ddf, __Cr_span_const_Style_b75b0, __Cr_span_const_Style_c0c9a,
    __Cr_span_const_Type_3553e, __Cr_span_const_Type_cb53b, __Cr_span_const_Type_d6991, __Cr_span_const_Type_fab96,
    span_const_ArithmeticOverflow, span_const_CaseFirst, span_const_CompactDisplay, span_const_CurrencyDisplay,
    span_const_CurrencySign, span_const_DateTimeStyle, span_const_Disambiguation, span_const_Display,
    span_const_DisplayCalendar, span_const_DisplayOffset, span_const_DisplayTimeZone, span_const_Fallback,
    span_const_FieldStyle, span_const_FormatMatcherOption, span_const_Granularity, span_const_HourCycle,
    span_const_LanguageDisplay, span_const_MatcherOption, span_const_Notation, span_const_Numeric,
    span_const_OffsetDisambiguation, span_const_RoundingPriority, span_const_Sensitivity, span_const_SignDisplay,
    span_const_TrailingZeroDisplay, span_const_TransitionDirection, span_const_UnitDisplay, span_const_Usage,
    span_const_UseGrouping, span_const_optional_Value, span_const_string_view,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSAny, DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Number, DirectHandle_Object,
    DirectHandle_String_,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_JSReceiver;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::FastD2I;
use crate::src::objects::casting::Cast_JSReceiver_Object_DirectHandle;
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_number_format::UseGrouping;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::objects::{IsNaN, Object};
use crate::src::objects::oddball_predicates::{IsTrue, IsUndefined};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;

// https://tc39.es/ecma402/#sec-getoptionsobject
pub unsafe fn GetOptionsObject(
    isolate: *mut Isolate,
    options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSReceiver {
    // 1. If options is undefined, then
    if IsUndefined(options.op_deref()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(
            isolate,
        )));
    }
    // 2. If Type(options) is Object, then
    if IsJSReceiver(options.op_deref()) {
        // a. Return options.
        return MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(
            Cast_JSReceiver_Object_DirectHandle(options, SourceLocation::CurrentIfDebug()),
        );
    }
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewTypeError(Isolate::factory(isolate__), message_template::kInvalidArgument).op_deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe)
}

// https://tc39.es/ecma402/#sec-coerceoptionstoobject
pub unsafe fn CoerceOptionsToObject(
    isolate: *mut Isolate,
    mut options: DirectHandle_Object,
    method_name: *const i8,
) -> MaybeDirectHandle_JSReceiver {
    // 1. If options is undefined, then
    if IsUndefined(options.op_deref()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle_JSReceiver::new_JSObject(Factory::NewJSObjectWithNullProto(Isolate::factory(
            isolate,
        )));
    }
    if !Object::ToObject_Object_DirectHandle(isolate, options, method_name).To_Object(&raw mut options) {
        return MaybeDirectHandle_JSReceiver::new_NullMaybeType(kNullMaybe);
    }
    MaybeDirectHandle_JSReceiver::new_JSReceiver_DirectHandle_JSReceiver(Cast_JSReceiver_Object_DirectHandle(
        options,
        SourceLocation::CurrentIfDebug(),
    ))
}

pub unsafe fn GetStringOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    result: *mut DirectHandle_String_,
) -> Maybe_bool {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle_Object::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(options),
        DirectHandle_Name::new_String__DirectHandle_String_(property),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    if IsUndefined(value.op_deref()) {
        return Just_bool_148(false);
    }
    // 2. c. Let value be ? ToString(value).
    let mut value_str = DirectHandle_String_::new();
    if !Object::ToString_Object_DirectHandle(isolate, value).To_String_(&raw mut value_str) {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // 2. e. return value
    *result = value_str;
    Just_bool_148(true)
}

pub unsafe fn GetBoolOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    result: *mut bool,
) -> Maybe_bool {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle_Object::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(options),
        DirectHandle_Name::new_String__DirectHandle_String_(property),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_bool::new_NullMaybeType(kNullMaybe);
    }
    // 2. If value is not undefined, then
    if !IsUndefined(value.op_deref()) {
        // 2. b. i. Let value be ToBoolean(value).
        *result = Object::BooleanValue_Isolate(value.op_deref(), isolate);
        // 2. e. return value
        return Just_bool_148(true);
    }
    Just_bool_148(false)
}

// https://tc39.es/ecma402/#sec-defaultnumberoption
pub unsafe fn DefaultNumberOption(
    isolate: *mut Isolate,
    value: DirectHandle_Object,
    min: i32,
    max: i32,
    fallback: i32,
    property: DirectHandle_String_,
) -> Maybe_i32 {
    // 2. Else, return fallback.
    if IsUndefined(value.op_deref()) {
        return Just_i32(fallback);
    }
    // 1. If value is not undefined, then
    // a. Let value be ? ToNumber(value).
    let mut value_num = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Number(&raw mut value_num) {
        return Maybe_i32::new_NullMaybeType(kNullMaybe);
    }
    // b. If value is NaN or less than minimum or greater than maximum, throw a
    // RangeError exception.
    if IsNaN(value_num.op_deref().base)
        || Object::NumberValue_Tagged_Number(value_num.op_deref()) < min as f64
        || Object::NumberValue_Tagged_Number(value_num.op_deref()) > max as f64
    {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_String_(
                    Isolate::factory(isolate__),
                    message_template::kPropertyValueOutOfRange,
                    property,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_i32::new_NullMaybeType(kNullMaybe);
    }
    // The max and min arguments are integers and the above check makes
    // sure that we are within the integer range making this double to
    // int conversion safe.
    //
    // c. Return floor(value).
    Just_i32_148(FastD2I(rt::math::floor(Object::NumberValue_Tagged_Number(value_num.op_deref()))))
}

// https://tc39.es/ecma402/#sec-getnumberoption
pub unsafe fn GetNumberOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    min: i32,
    max: i32,
    fallback: i32,
) -> Maybe_i32 {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle_Name::new_String__DirectHandle_String_(property),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_i32::new_NullMaybeType(kNullMaybe);
    }
    // Return ? DefaultNumberOption(value, minimum, maximum, fallback).
    DefaultNumberOption(isolate, value, min, max, fallback, property)
}

// https://tc39.es/ecma262/#sec-getoption while type is "number"
pub unsafe fn GetNumberOptionAsDouble(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    default_value: f64,
) -> Maybe_f64 {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle_Object::new();
    if !JSReceiver::GetProperty_DirectHandle_Name(
        isolate,
        options,
        DirectHandle_Name::new_String__DirectHandle_String_(property),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 2. If value is undefined, then
    if IsUndefined(value.op_deref()) {
        // b. Return default.
        return Just_f64(default_value);
    }
    // 4. Else if type is "number", then
    // a. Set value to ? ToNumber(value).
    let mut value_num = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Number(&raw mut value_num) {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // b. If value is NaN, throw a RangeError exception.
    if IsNaN(value_num.op_deref().base) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_DirectHandle_String_(
                    Isolate::factory(isolate__),
                    message_template::kPropertyValueOutOfRange,
                    property,
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 7. Return value.
    Just_f64_148(Object::NumberValue_Tagged_Number(value_num.op_deref()))
}

// ECMA402 9.2.10. GetOption( options, property, type, values, fallback)
// https://tc39.es/ecma402/#sec-getoption and
// https://tc39.es/proposal-temporal/#sec-getoption
//
// This is specialized for the case when type is string, and when you are
// passing in a list of values to match against. If you just wish to get the
// string, use the overload above. This function expects a list of
// `enum_values`, which it will return on matching the corresponding
// (index-wise) str_values entry, which is useful when trying to match against
// an options list. If you do not need a particular enum but still wish to match
// against a list of values, just pass in str_values twice.
//
// The enum in the enum_values is the corresponding value to the strings
// in the str_values. If the option does not contains name,
// default_value will be return. If default_value is not set, fallback
// is treated as REQUIRED and this will error when a value cannot be matched.
pub unsafe fn internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_9b098(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Type_fab96,
    mut default_value: __Cr_optional_Type_13f6f,
) -> v8_Maybe_Type_9cb81 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Type_135_83acc();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Type_Type_ref_140_41635(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Type_Type_ref_140_41635(*__Cr_optional_Type_13f6f::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Type_135_83acc()
}

pub unsafe fn GetStringOption_optional_Value(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_optional_Value,
    mut default_value: optional_optional_Value,
) -> Maybe_optional_Value {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_optional_Value();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_optional_Value(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_optional_Value(*optional_optional_Value::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_string_view,
    mut default_value: optional_string_view,
) -> Maybe_string_view {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_string_view();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_string_view(*enum_values.op_index(i));
            }
        }
    } else if __optional_storage_base_string_view::has_value(&raw const default_value.base.base.base.base.base) {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_string_view(*optional_string_view::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_ArithmeticOverflow,
    mut default_value: optional_ArithmeticOverflow,
) -> Maybe_ArithmeticOverflow {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_ArithmeticOverflow();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_ArithmeticOverflow(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_ArithmeticOverflow(*optional_ArithmeticOverflow::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Disambiguation,
    mut default_value: optional_Disambiguation,
) -> Maybe_Disambiguation {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Disambiguation();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Disambiguation(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Disambiguation(*optional_Disambiguation::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_DisplayCalendar,
    mut default_value: optional_DisplayCalendar,
) -> Maybe_DisplayCalendar {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_DisplayCalendar();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_DisplayCalendar(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_DisplayCalendar(*optional_DisplayCalendar::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_DisplayOffset,
    mut default_value: optional_DisplayOffset,
) -> Maybe_DisplayOffset {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_DisplayOffset();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_DisplayOffset(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_DisplayOffset(*optional_DisplayOffset::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_DisplayTimeZone,
    mut default_value: optional_DisplayTimeZone,
) -> Maybe_DisplayTimeZone {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_DisplayTimeZone();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_DisplayTimeZone(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_DisplayTimeZone(*optional_DisplayTimeZone::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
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
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_OffsetDisambiguation,
    mut default_value: optional_OffsetDisambiguation,
) -> Maybe_OffsetDisambiguation {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_OffsetDisambiguation();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_OffsetDisambiguation(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_OffsetDisambiguation(*optional_OffsetDisambiguation::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_OffsetDisambiguation()
}

pub unsafe fn internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_a7e95(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_RoundingMode_86801,
    mut default_value: __Cr_optional_RoundingMode_e512e,
) -> v8_Maybe_RoundingMode_cbc18 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_RoundingMode_135_11dd7();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_RoundingMode_RoundingMode_ref_140_72b32(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_RoundingMode_RoundingMode_ref_140_72b32(*__Cr_optional_RoundingMode_e512e::value(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_RoundingMode_135_11dd7()
}

pub unsafe fn GetStringOption_TransitionDirection(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_TransitionDirection,
    mut default_value: optional_TransitionDirection,
) -> Maybe_TransitionDirection {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_TransitionDirection();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_TransitionDirection(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_TransitionDirection(*optional_TransitionDirection::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_TransitionDirection()
}

pub unsafe fn GetStringOption_CaseFirst(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_CaseFirst,
    mut default_value: optional_CaseFirst,
) -> Maybe_CaseFirst {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_CaseFirst();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_CaseFirst(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_CaseFirst(*optional_CaseFirst::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_CaseFirst()
}

pub unsafe fn GetStringOption_CurrencyDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_CurrencyDisplay,
    mut default_value: optional_CurrencyDisplay,
) -> Maybe_CurrencyDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_CurrencyDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_CurrencyDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_CurrencyDisplay(*optional_CurrencyDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_CurrencyDisplay()
}

pub unsafe fn GetStringOption_CurrencySign(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_CurrencySign,
    mut default_value: optional_CurrencySign,
) -> Maybe_CurrencySign {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_CurrencySign();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_CurrencySign(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_CurrencySign(*optional_CurrencySign::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_CurrencySign()
}

pub unsafe fn GetStringOption_Sensitivity(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Sensitivity,
    mut default_value: optional_Sensitivity,
) -> Maybe_Sensitivity {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Sensitivity();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Sensitivity(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Sensitivity(*optional_Sensitivity::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Sensitivity()
}

pub unsafe fn GetStringOption_SignDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_SignDisplay,
    mut default_value: optional_SignDisplay,
) -> Maybe_SignDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_SignDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_SignDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_SignDisplay(*optional_SignDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_SignDisplay()
}

pub unsafe fn internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_8039b(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Style_6c534,
    mut default_value: __Cr_optional_Style_044c5,
) -> v8_Maybe_Style_09df2 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Style_135_1b2b5();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Style_Style_ref_140_3f2e2(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Style_Style_ref_140_3f2e2(*__Cr_optional_Style_044c5::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Style_135_1b2b5()
}

pub unsafe fn internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_feeae(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Style_90ddf,
    mut default_value: __Cr_optional_Style_55b45,
) -> v8_Maybe_Style_4ebe4 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Style_135_f9f23();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Style_Style_ref_140_490e7(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Style_Style_ref_140_490e7(*__Cr_optional_Style_55b45::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Style_135_f9f23()
}

pub unsafe fn internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c081e(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Type_d6991,
    mut default_value: __Cr_optional_Type_0495f,
) -> v8_Maybe_Type_7f300 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Type_135_7bf8a();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Type_Type_ref_140_6f793(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Type_Type_ref_140_6f793(*__Cr_optional_Type_0495f::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Type_135_7bf8a()
}

pub unsafe fn GetStringOption_UnitDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_UnitDisplay,
    mut default_value: optional_UnitDisplay,
) -> Maybe_UnitDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_UnitDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_UnitDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_UnitDisplay(*optional_UnitDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_UnitDisplay()
}

pub unsafe fn GetStringOption_Usage(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Usage,
    mut default_value: optional_Usage,
) -> Maybe_Usage {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Usage();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Usage(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Usage(*optional_Usage::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Usage()
}

pub unsafe fn GetStringOption_FormatMatcherOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_FormatMatcherOption,
    mut default_value: optional_FormatMatcherOption,
) -> Maybe_FormatMatcherOption {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_FormatMatcherOption();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_FormatMatcherOption(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_FormatMatcherOption(*optional_FormatMatcherOption::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_FormatMatcherOption()
}

pub unsafe fn GetStringOption_CompactDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_CompactDisplay,
    mut default_value: optional_CompactDisplay,
) -> Maybe_CompactDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_CompactDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_CompactDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_CompactDisplay(*optional_CompactDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_CompactDisplay()
}

pub unsafe fn GetStringOption_MatcherOption(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_MatcherOption,
    mut default_value: optional_MatcherOption,
) -> Maybe_MatcherOption {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_MatcherOption();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_MatcherOption(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_MatcherOption(*optional_MatcherOption::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_MatcherOption()
}

pub unsafe fn GetStringOption_Notation(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Notation,
    mut default_value: optional_Notation,
) -> Maybe_Notation {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Notation();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Notation(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Notation(*optional_Notation::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Notation()
}

pub unsafe fn internal_GetStringOption_RoundingMode_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_1cd25(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_RoundingMode_0e729,
    mut default_value: __Cr_optional_RoundingMode_36518,
) -> v8_Maybe_RoundingMode_3f581 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_RoundingMode_135_3ff62();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_RoundingMode_RoundingMode_ref_140_b6653(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_RoundingMode_RoundingMode_ref_140_b6653(*__Cr_optional_RoundingMode_36518::value(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_RoundingMode_135_3ff62()
}

pub unsafe fn GetStringOption_RoundingPriority(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_RoundingPriority,
    mut default_value: optional_RoundingPriority,
) -> Maybe_RoundingPriority {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_RoundingPriority();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_RoundingPriority(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_RoundingPriority(*optional_RoundingPriority::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_RoundingPriority()
}

pub unsafe fn GetStringOption_TrailingZeroDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_TrailingZeroDisplay,
    mut default_value: optional_TrailingZeroDisplay,
) -> Maybe_TrailingZeroDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_TrailingZeroDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_TrailingZeroDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_TrailingZeroDisplay(*optional_TrailingZeroDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_TrailingZeroDisplay()
}

pub unsafe fn GetStringOption_DateTimeStyle(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_DateTimeStyle,
    mut default_value: optional_DateTimeStyle,
) -> Maybe_DateTimeStyle {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_DateTimeStyle();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_DateTimeStyle(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_DateTimeStyle(*optional_DateTimeStyle::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_DateTimeStyle()
}

pub unsafe fn GetStringOption_HourCycle(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_HourCycle,
    mut default_value: optional_HourCycle,
) -> Maybe_HourCycle {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_HourCycle();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_HourCycle(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_HourCycle(*optional_HourCycle::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_HourCycle()
}

pub unsafe fn GetStringOption_Fallback(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Fallback,
    mut default_value: optional_Fallback,
) -> Maybe_Fallback {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Fallback();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Fallback(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Fallback(*optional_Fallback::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Fallback()
}

pub unsafe fn GetStringOption_LanguageDisplay(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_LanguageDisplay,
    mut default_value: optional_LanguageDisplay,
) -> Maybe_LanguageDisplay {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_LanguageDisplay();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_LanguageDisplay(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_LanguageDisplay(*optional_LanguageDisplay::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_LanguageDisplay()
}

pub unsafe fn internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b22c7(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Style_c0c9a,
    mut default_value: __Cr_optional_Style_37929,
) -> v8_Maybe_Style_6c9a7 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Style_135_82fb8();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Style_Style_ref_140_13c25(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Style_Style_ref_140_13c25(*__Cr_optional_Style_37929::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Style_135_82fb8()
}

pub unsafe fn GetStringOption_Display(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Display,
    mut default_value: optional_Display,
) -> Maybe_Display {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Display();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Display(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Display(*optional_Display::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Display()
}

pub unsafe fn GetStringOption_FieldStyle(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_FieldStyle,
    mut default_value: optional_FieldStyle,
) -> Maybe_FieldStyle {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_FieldStyle();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_FieldStyle(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_FieldStyle(*optional_FieldStyle::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_FieldStyle()
}

pub unsafe fn internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_b9a95(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Style_714cc,
    mut default_value: __Cr_optional_Style_37603,
) -> v8_Maybe_Style_0ac02 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Style_135_30e89();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Style_Style_ref_140_196a5(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Style_Style_ref_140_196a5(*__Cr_optional_Style_37603::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Style_135_30e89()
}

pub unsafe fn internal_GetStringOption_Style_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_8cc2c(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Style_b75b0,
    mut default_value: __Cr_optional_Style_4e55c,
) -> v8_Maybe_Style_93f63 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Style_135_fad61();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Style_Style_ref_140_4ce8b(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Style_Style_ref_140_4ce8b(*__Cr_optional_Style_4e55c::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Style_135_fad61()
}

pub unsafe fn internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_336e5(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Type_3553e,
    mut default_value: __Cr_optional_Type_513de,
) -> v8_Maybe_Type_a4402 {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Type_135_ace51();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Type_Type_ref_140_1eb3b(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Type_Type_ref_140_1eb3b(*__Cr_optional_Type_513de::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Type_135_ace51()
}

pub unsafe fn internal_GetStringOption_Type_Isolate_ptr_DirectHandle_JSReceiver_DirectHandl_c0f07(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: __Cr_span_const_Type_cb53b,
    mut default_value: __Cr_optional_Type_6390d,
) -> v8_Maybe_Type_49f0e {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return v8_Nothing_Type_135_92293();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return v8_Just_Type_Type_ref_140_1e0b5(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return v8_Just_Type_Type_ref_140_1e0b5(*__Cr_optional_Type_6390d::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    v8_Nothing_Type_135_92293()
}

pub unsafe fn GetStringOption_Numeric(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Numeric,
    mut default_value: optional_Numeric,
) -> Maybe_Numeric {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Numeric();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Numeric(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Numeric(*optional_Numeric::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Numeric()
}

pub unsafe fn GetStringOption_Granularity(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: DirectHandle_String_,
    method_name: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_Granularity,
    mut default_value: optional_Granularity,
) -> Maybe_Granularity {
    let mut found_string = DirectHandle_String_::new();
    let found = GetStringOption(isolate, options, property, method_name, &raw mut found_string);
    if found.IsEmpty() {
        return Nothing_Granularity();
    }
    if Maybe_bool::FromJust_const(&raw const found) {
        for i in 0..str_values.size() {
            if String_::IsEqualTo_0_Isolate_ptr(
                found_string.op_arrow().op_arrow().op_arrow(),
                *str_values.op_index(i),
                isolate,
            ) {
                return Just_Granularity(*enum_values.op_index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return Just_Granularity(*optional_Granularity::value(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::undefined_string(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a RangeError exception.
    let method_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        method_name,
        allocation_type::kYoung,
    ));
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_5e7b(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                found_string,
                method_str,
                property,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Nothing_Granularity()
}

// A helper template to get string from option into a enum.
// The enum in the enum_values is the corresponding value to the strings
// in the str_values. If the option does not contains name,
// default_value will be return.
pub unsafe fn GetStringOrBooleanOption_UseGrouping(
    isolate: *mut Isolate,
    options: DirectHandle_JSReceiver,
    property: *const i8,
    method: *const i8,
    str_values: span_const_string_view,
    enum_values: span_const_UseGrouping,
    true_value: UseGrouping,
    false_value: UseGrouping,
    fallback_value: UseGrouping,
) -> Maybe_UseGrouping {
    let factory = Isolate::factory(isolate);
    let property_str = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
        factory as *mut FactoryBase_Factory,
        property,
        allocation_type::kYoung,
    ));
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle_Object::new();
    if !Object::GetPropertyOrElement_DirectHandle_Name(
        isolate,
        DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(options),
        DirectHandle_Name::new_String__DirectHandle_String_(property_str),
    )
    .To_Object_DirectHandle_Object_ptr(&raw mut value)
    {
        return Maybe_UseGrouping::new(kNullMaybe);
    }
    // 2. If value is undefined, then return fallback.
    if IsUndefined(value.op_deref()) {
        return Just_UseGrouping(fallback_value);
    }
    // 3. If value is true, then return trueValue.
    if IsTrue(value.op_deref()) {
        return Just_UseGrouping(true_value);
    }
    // 4. Let valueBoolean be ToBoolean(value).
    let valueBoolean = Object::BooleanValue_Isolate(value.op_deref(), isolate);
    // 5. If valueBoolean is false, then return valueBoolean.
    if !valueBoolean {
        return Just_UseGrouping(false_value);
    }
    let mut value_str = DirectHandle_String_::new();
    if !Object::ToString_Object_DirectHandle(isolate, value).To_String_(&raw mut value_str) {
        return Maybe_UseGrouping::new(kNullMaybe);
    }
    // 7. If value is *"true"* or *"false"*, return _fallback_.
    if String_::Equals_Isolate_ptr(
        isolate,
        value_str,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::true_string(
            factory as *mut FactoryBase_Factory,
        )),
    ) || String_::Equals_Isolate_ptr(
        isolate,
        value_str,
        DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::false_string(
            factory as *mut FactoryBase_Factory,
        )),
    ) {
        return Just_UseGrouping(fallback_value);
    }
    // 8. If values does not contain an element equal to _value_, throw a
    // *RangeError* exception.
    // 9. Return value.
    for i in 0..str_values.size() {
        if String_::IsEqualTo_0_Isolate_ptr(
            value_str.op_arrow().op_arrow().op_arrow(),
            *str_values.op_index(i),
            isolate,
        ) {
            return Just_UseGrouping(*enum_values.op_index(i));
        }
    }
    let isolate__ = isolate;
    Isolate::Throw(
        isolate__,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::NewRangeError_76d3(
                Isolate::factory(isolate__),
                message_template::kValueOutOfRange,
                value,
                FactoryBase_Factory::NewStringFromAsciiChecked(
                    factory as *mut FactoryBase_Factory,
                    method,
                    allocation_type::kYoung,
                ),
                property_str,
            )
            .op_deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    Maybe_UseGrouping::new(kNullMaybe)
}
