// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/option-utils.cc, src/objects/option-utils.h

use crate::experimental::redline::fast::scope::New;
use crate::include::v8_maybe::{
    Maybe, MaybeStringView, NULL_MAYBE, just, just_move, nothing, nothing_case_first, nothing_compact_display,
    nothing_currency_display, nothing_currency_sign, nothing_date_time_style, nothing_field_style,
    nothing_format_matcher_option, nothing_hour_cycle, nothing_intl_notation, nothing_js_display_names_fallback,
    nothing_js_display_names_style, nothing_js_duration_format_display, nothing_js_duration_format_style,
    nothing_js_list_format_style, nothing_js_list_format_type, nothing_js_plural_rules_type,
    nothing_js_relative_time_format_numeric, nothing_js_segmenter_granularity, nothing_language_display,
    nothing_make_type, nothing_matcher_option, nothing_rounding_mode, nothing_rounding_priority, nothing_sensitivity,
    nothing_sign_display, nothing_style, nothing_style_2, nothing_trailing_zero_display, nothing_type,
    nothing_unit_display, nothing_unit_value, nothing_usage,
};
use crate::lib::optional::{OptionalStorageBaseStringView, OptionalStringView, optional};
use crate::lib::span::{SpanStringViewBasicStringViewConst, SpanUnitValue, span};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception_2, assign_return_on_exception_3, maybe_return, throw_new_error_return_value,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::fast_d2_i;
use crate::src::objects::js_relative_time_format;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::intl_objects::{
    CompactDisplay, IntlNotation, IntlRoundingMode, MatcherOption, RoundingPriority, TrailingZeroDisplay,
};
use crate::src::objects::js_break_iterator::MakeType;
use crate::src::objects::js_collator::{CaseFirst, Sensitivity, Usage};
use crate::src::objects::js_date_time_format::{DateTimeStyle, FormatMatcherOption, HourCycle};
use crate::src::objects::js_display_names::{JSDisplayNamesFallback, JSDisplayNamesStyle, LanguageDisplay, Type};
use crate::src::objects::js_duration_format::{FieldStyle, JSDurationFormatDisplay, JSDurationFormatStyle};
use crate::src::objects::js_list_format::{JSListFormatStyle, JSListFormatType};
use crate::src::objects::js_number_format::{CurrencyDisplay, CurrencySign, SignDisplay, Style, UnitDisplay, UseGrouping};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_plural_rules::JSPluralRulesType;
use crate::src::objects::js_relative_time_format::JSRelativeTimeFormatNumeric;
use crate::src::objects::js_segmenter::JSSegmenterGranularity;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, is_nan};
use crate::src::objects::oddball_predicates::{is_true_object, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::UnionHeapNumberBigInt;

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
pub unsafe fn get_string_option_string_view_make_type(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<MakeType, *const MakeType>,
    mut default_value: optional<MakeType>,
) -> Maybe<MakeType> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_make_type());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<MakeType>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<MakeType>(*optional::<MakeType>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_make_type(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_unit_value(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: SpanUnitValue,
    mut default_value: optional<optional<u32>>,
) -> Maybe<optional<u32>> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_unit_value());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<optional<u32>>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<optional<u32>>(*optional::<optional<u32>>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_unit_value(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_string_view(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: SpanStringViewBasicStringViewConst,
    mut default_value: OptionalStringView,
) -> MaybeStringView {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing::<basic_string_view<i8, CharTraitsI8>>());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<basic_string_view<i8, CharTraitsI8>>(*enum_values.index(i));
            }
        }
    } else if OptionalStorageBaseStringView::has_value_3(&raw const default_value.base.base.base.base.base) {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<basic_string_view<i8, CharTraitsI8>>(*OptionalStringView::value_mut_2(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(
        nothing::<basic_string_view<i8, CharTraitsI8>>(),
        isolate,
        found_string,
        method_str,
        property
    );
}

pub unsafe fn get_string_option_string_view<T: Copy>(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<T, *const T>,
    mut default_value: optional<T>,
) -> Maybe<T>
where
    T: New,
{
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing::<T>());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<T>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<T>(*optional::<T>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing::<T>(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_case_first(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<CaseFirst, *const CaseFirst>,
    mut default_value: optional<CaseFirst>,
) -> Maybe<CaseFirst> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_case_first());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<CaseFirst>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<CaseFirst>(*optional::<CaseFirst>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_case_first(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_currency_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<CurrencyDisplay, *const CurrencyDisplay>,
    mut default_value: optional<CurrencyDisplay>,
) -> Maybe<CurrencyDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_currency_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<CurrencyDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<CurrencyDisplay>(*optional::<CurrencyDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_currency_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_currency_sign(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<CurrencySign, *const CurrencySign>,
    mut default_value: optional<CurrencySign>,
) -> Maybe<CurrencySign> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_currency_sign());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<CurrencySign>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<CurrencySign>(*optional::<CurrencySign>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_currency_sign(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_sensitivity(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<Sensitivity, *const Sensitivity>,
    mut default_value: optional<Sensitivity>,
) -> Maybe<Sensitivity> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_sensitivity());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<Sensitivity>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<Sensitivity>(*optional::<Sensitivity>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_sensitivity(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_sign_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<SignDisplay, *const SignDisplay>,
    mut default_value: optional<SignDisplay>,
) -> Maybe<SignDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_sign_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<SignDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<SignDisplay>(*optional::<SignDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_sign_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<Style, *const Style>,
    mut default_value: optional<Style>,
) -> Maybe<Style> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_style_2());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<Style>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<Style>(*optional::<Style>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_style_2(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_style_2(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<js_relative_time_format::Style, *const js_relative_time_format::Style>,
    mut default_value: optional<js_relative_time_format::Style>,
) -> Maybe<js_relative_time_format::Style> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<js_relative_time_format::Style>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<js_relative_time_format::Style>(*optional::<js_relative_time_format::Style>::value_mut(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_type(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<Type, *const Type>,
    mut default_value: optional<Type>,
) -> Maybe<Type> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_type());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<Type>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<Type>(*optional::<Type>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_type(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_unit_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<UnitDisplay, *const UnitDisplay>,
    mut default_value: optional<UnitDisplay>,
) -> Maybe<UnitDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_unit_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<UnitDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<UnitDisplay>(*optional::<UnitDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_unit_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_usage(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<Usage, *const Usage>,
    mut default_value: optional<Usage>,
) -> Maybe<Usage> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_usage());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<Usage>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<Usage>(*optional::<Usage>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_usage(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_format_matcher_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<FormatMatcherOption, *const FormatMatcherOption>,
    mut default_value: optional<FormatMatcherOption>,
) -> Maybe<FormatMatcherOption> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_format_matcher_option());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<FormatMatcherOption>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<FormatMatcherOption>(*optional::<FormatMatcherOption>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_format_matcher_option(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_compact_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<CompactDisplay, *const CompactDisplay>,
    mut default_value: optional<CompactDisplay>,
) -> Maybe<CompactDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_compact_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<CompactDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<CompactDisplay>(*optional::<CompactDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_compact_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_matcher_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<MatcherOption, *const MatcherOption>,
    mut default_value: optional<MatcherOption>,
) -> Maybe<MatcherOption> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_matcher_option());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<MatcherOption>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<MatcherOption>(*optional::<MatcherOption>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_matcher_option(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_intl_notation(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<IntlNotation, *const IntlNotation>,
    mut default_value: optional<IntlNotation>,
) -> Maybe<IntlNotation> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_intl_notation());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<IntlNotation>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<IntlNotation>(*optional::<IntlNotation>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_intl_notation(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_rounding_mode(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<IntlRoundingMode, *const IntlRoundingMode>,
    mut default_value: optional<IntlRoundingMode>,
) -> Maybe<IntlRoundingMode> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_rounding_mode());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<IntlRoundingMode>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<IntlRoundingMode>(*optional::<IntlRoundingMode>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_rounding_mode(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_rounding_priority(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<RoundingPriority, *const RoundingPriority>,
    mut default_value: optional<RoundingPriority>,
) -> Maybe<RoundingPriority> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_rounding_priority());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<RoundingPriority>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<RoundingPriority>(*optional::<RoundingPriority>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_rounding_priority(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_trailing_zero_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<TrailingZeroDisplay, *const TrailingZeroDisplay>,
    mut default_value: optional<TrailingZeroDisplay>,
) -> Maybe<TrailingZeroDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_trailing_zero_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<TrailingZeroDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<TrailingZeroDisplay>(*optional::<TrailingZeroDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_trailing_zero_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_date_time_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<DateTimeStyle, *const DateTimeStyle>,
    mut default_value: optional<DateTimeStyle>,
) -> Maybe<DateTimeStyle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_date_time_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<DateTimeStyle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<DateTimeStyle>(*optional::<DateTimeStyle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_date_time_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_hour_cycle(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<HourCycle, *const HourCycle>,
    mut default_value: optional<HourCycle>,
) -> Maybe<HourCycle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_hour_cycle());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<HourCycle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<HourCycle>(*optional::<HourCycle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_hour_cycle(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_display_names_fallback(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSDisplayNamesFallback, *const JSDisplayNamesFallback>,
    mut default_value: optional<JSDisplayNamesFallback>,
) -> Maybe<JSDisplayNamesFallback> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_display_names_fallback());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSDisplayNamesFallback>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSDisplayNamesFallback>(*optional::<JSDisplayNamesFallback>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_display_names_fallback(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_language_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<LanguageDisplay, *const LanguageDisplay>,
    mut default_value: optional<LanguageDisplay>,
) -> Maybe<LanguageDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_language_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<LanguageDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<LanguageDisplay>(*optional::<LanguageDisplay>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_language_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_display_names_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSDisplayNamesStyle, *const JSDisplayNamesStyle>,
    mut default_value: optional<JSDisplayNamesStyle>,
) -> Maybe<JSDisplayNamesStyle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_display_names_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSDisplayNamesStyle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSDisplayNamesStyle>(*optional::<JSDisplayNamesStyle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_display_names_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_duration_format_display(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSDurationFormatDisplay, *const JSDurationFormatDisplay>,
    mut default_value: optional<JSDurationFormatDisplay>,
) -> Maybe<JSDurationFormatDisplay> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_duration_format_display());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSDurationFormatDisplay>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSDurationFormatDisplay>(*optional::<JSDurationFormatDisplay>::value_mut(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_duration_format_display(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_field_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<FieldStyle, *const FieldStyle>,
    mut default_value: optional<FieldStyle>,
) -> Maybe<FieldStyle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_field_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<FieldStyle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<FieldStyle>(*optional::<FieldStyle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_field_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_duration_format_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSDurationFormatStyle, *const JSDurationFormatStyle>,
    mut default_value: optional<JSDurationFormatStyle>,
) -> Maybe<JSDurationFormatStyle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_duration_format_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSDurationFormatStyle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSDurationFormatStyle>(*optional::<JSDurationFormatStyle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_duration_format_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_list_format_style(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSListFormatStyle, *const JSListFormatStyle>,
    mut default_value: optional<JSListFormatStyle>,
) -> Maybe<JSListFormatStyle> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_list_format_style());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSListFormatStyle>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSListFormatStyle>(*optional::<JSListFormatStyle>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_list_format_style(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_list_format_type(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSListFormatType, *const JSListFormatType>,
    mut default_value: optional<JSListFormatType>,
) -> Maybe<JSListFormatType> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_list_format_type());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSListFormatType>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSListFormatType>(*optional::<JSListFormatType>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_list_format_type(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_plural_rules_type(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSPluralRulesType, *const JSPluralRulesType>,
    mut default_value: optional<JSPluralRulesType>,
) -> Maybe<JSPluralRulesType> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_plural_rules_type());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSPluralRulesType>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSPluralRulesType>(*optional::<JSPluralRulesType>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_plural_rules_type(), isolate, found_string, method_str, property);
}

pub unsafe fn get_string_option_string_view_js_relative_time_format_numeric(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSRelativeTimeFormatNumeric, *const JSRelativeTimeFormatNumeric>,
    mut default_value: optional<JSRelativeTimeFormatNumeric>,
) -> Maybe<JSRelativeTimeFormatNumeric> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_relative_time_format_numeric());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSRelativeTimeFormatNumeric>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSRelativeTimeFormatNumeric>(*optional::<JSRelativeTimeFormatNumeric>::value_mut(
            &raw mut default_value,
        ));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(
        nothing_js_relative_time_format_numeric(),
        isolate,
        found_string,
        method_str,
        property
    );
}

pub unsafe fn get_string_option_string_view_js_segmenter_granularity(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<JSSegmenterGranularity, *const JSSegmenterGranularity>,
    mut default_value: optional<JSSegmenterGranularity>,
) -> Maybe<JSSegmenterGranularity> {
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = DirectHandle::<String>::new();
    let found = get_string_option(isolate, options, property, method_name, &raw mut found_string);
    maybe_return!(found, nothing_js_segmenter_granularity());
    // 2. d. if values is not undefined, then

    if Maybe::<bool>::from_just(&raw const found) {
        for i in 0..str_values.size() {
            if String::is_equal_to_string_view_with_isolate(
                found_string.arrow().arrow().arrow(),
                *str_values.index(i),
                isolate,
            ) {
                return just::<JSSegmenterGranularity>(*enum_values.index(i));
            }
        }
    } else if default_value.base.base.base.base.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just::<JSSegmenterGranularity>(*optional::<JSSegmenterGranularity>::value_mut(&raw mut default_value));
    }
    // For the error
    if found_string.is_null() {
        found_string = DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::undefined_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        method_name,
        AllocationType::Young,
    ));
    throw_new_error_return_value!(nothing_js_segmenter_granularity(), isolate, found_string, method_str, property);
}

/// A helper template to get string from option into a enum.
/// The enum in the enum_values is the corresponding value to the strings
/// in the str_values. If the option does not contains name,
/// default_value will be return.
pub unsafe fn get_string_or_boolean_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: *const i8,
    method: *const i8,
    str_values: SpanStringViewBasicStringViewConst,
    enum_values: span<UseGrouping, *const UseGrouping>,
    true_value: UseGrouping,
    false_value: UseGrouping,
    fallback_value: UseGrouping,
) -> Maybe<UseGrouping> {
    let factory = Isolate::factory(isolate);
    let property_str = DirectHandle::<String>::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        factory as *mut FactoryBase<Factory>,
        property,
        AllocationType::Young,
    ));
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !Object::get_property_or_element(
        isolate,
        DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(options),
        DirectHandle::<Name>::from_direct_handle(property_str),
    )
    .to_direct_handle(&raw mut value)
    {
        return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
    }
    // 2. If value is undefined, then return fallback.
    if is_undefined_object(value.deref_object()) {
        return just::<UseGrouping>(fallback_value);
    }
    // 3. If value is true, then return trueValue.
    if is_true_object(value.deref_object()) {
        return just::<UseGrouping>(true_value);
    }
    // 4. Let valueBoolean be ToBoolean(value).
    let value_boolean = Object::boolean_value::<Isolate>(value.deref_object(), isolate);
    // 5. If valueBoolean is false, then return valueBoolean.
    if !value_boolean {
        return just::<UseGrouping>(false_value);
    }
    let mut value_str = DirectHandle::<String>::new();
    // 6. Let value be ? ToString(value).
    if !Object::to_string_object_direct_handle(isolate, value).to(&raw mut value_str) {
        return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
    }
    // 7. If value is *"true"* or *"false"*, return _fallback_.
    if String::equals_isolate(
        isolate,
        value_str,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::true_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
    ) || String::equals_isolate(
        isolate,
        value_str,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::false_string::<Isolate>(
            factory as *mut FactoryBase<Factory>,
        )),
    ) {
        return just::<UseGrouping>(fallback_value);
    }
    // 8. If values does not contain an element equal to _value_, throw a
    // *range_error* exception.
    // 9. Return value.
    for i in 0..str_values.size() {
        if String::is_equal_to_string_view_with_isolate(
            value_str.arrow().arrow().arrow(),
            *str_values.index(i),
            isolate,
        ) {
            return just::<UseGrouping>(*enum_values.index(i));
        }
    }
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_range_error_with_args_and_args_object(
                Isolate::factory(isolate),
                MessageTemplate::ValueOutOfRange,
                value,
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    factory as *mut FactoryBase<Factory>,
                    method,
                    AllocationType::Young,
                ),
                property_str,
            )
            .deref()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
}

/// https://tc39.es/ecma262/#sec-getoptionsobject
/// https://tc39.es/ecma402/#sec-getoptionsobject
pub unsafe fn get_options_object(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if is_undefined_object(options.deref_object()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::from_handle::<JSObject>(Factory::new_js_object_with_null_proto(Isolate::factory(
            isolate,
        )));
    }
    // 2. If Type(options) is Object, then
    if is_js_receiver(options.deref_object()) {
        // a. Return options.
        return MaybeDirectHandle::from_direct_handle(cast::<
            DirectHandle<Object>,
            DirectHandle<JSReceiver>,
            JSReceiver,
            Object,
        >(options));
    }
    // 3. Throw a TypeError exception.
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::InvalidArgument).deref().base.base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
        false,
    );
    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
}

/// https://tc39.es/ecma402/#sec-coerceoptionstoobject
pub unsafe fn coerce_options_to_object(
    isolate: *mut Isolate,
    mut options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if is_undefined_object(options.deref_object()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::from_handle::<JSObject>(Factory::new_js_object_with_null_proto(Isolate::factory(
            isolate,
        )));
    }
    // 2. Return ? ToObject(options).
    if !Object::to_object_object_direct_handle(isolate, options, method_name).to_object(&raw mut options) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(
        options,
    ))
}

pub unsafe fn get_string_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    result: *mut DirectHandle<String>,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut value,
        Object::get_property_or_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(options),
            DirectHandle::<Name>::from_direct_handle(property)
        )
    );
    if is_undefined_object(value.deref_object()) {
        return just_move::<bool>(false);
    }
    // 2. c. Let value be ? ToString(value).
    let mut value_str = DirectHandle::<String>::new();
    assign_return_on_exception_3!(&raw mut value_str, Object::to_string_object_direct_handle(isolate, value));
    // 2. d. if values is not undefined, then
    // Skip: this overload is only for when values is undefined

    // 2. e. return value
    *result = value_str;
    just_move::<bool>(true)
}

pub unsafe fn get_bool_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: *const i8,
    result: *mut bool,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut value,
        Object::get_property_or_element(
            isolate,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_receiver(options),
            DirectHandle::<Name>::from_direct_handle(property)
        )
    );
    // 2. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // 2. b. i. Let value be ToBoolean(value).
        *result = Object::boolean_value::<Isolate>(value.deref_object(), isolate);
        // 2. e. return value
        return just_move::<bool>(true);
    }
    just_move::<bool>(false)
}

/// https://tc39.es/ecma402/#sec-defaultnumberoption
pub unsafe fn default_number_option(
    isolate: *mut Isolate,
    value: DirectHandle<Object>,
    min: i32,
    max: i32,
    fallback: i32,
    property: DirectHandle<String>,
) -> Maybe<i32> {
    // 2. Else, return fallback.
    if is_undefined_object(value.deref_object()) {
        return just::<i32>(fallback);
    }
    // 1. If value is not undefined, then
    // a. Let value be ? ToNumber(value).
    let mut value_num = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, value).to(&raw mut value_num) {
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // b. If value is NaN or less than minimum or greater than maximum, throw a
    // range_error exception.
    if is_nan(value_num.deref_3().base)
        || Object::number_value(value_num.deref_3()) < min as f64
        || Object::number_value(value_num.deref_3()) > max as f64
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args::<String>(
                    Isolate::factory(isolate),
                    MessageTemplate::PropertyValueOutOfRange,
                    property,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // The max and min arguments are integers and the above check makes
    // sure that we are within the integer range making this double to
    // int conversion safe.
    //
    // c. Return floor(value).
    just_move::<i32>(fast_d2_i(rt::math::floor(Object::number_value(value_num.deref_3()))))
}

/// https://tc39.es/ecma402/#sec-getnumberoption
pub unsafe fn get_number_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    min: i32,
    max: i32,
    fallback: i32,
) -> Maybe<i32> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(isolate, options, DirectHandle::<Name>::from_direct_handle(property))
        .to_direct_handle(&raw mut value)
    {
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // Return ? DefaultNumberOption(value, minimum, maximum, fallback).
    default_number_option(isolate, value, min, max, fallback, property)
}

/// https://tc39.es/ecma262/#sec-getoption while type is "number"
pub unsafe fn get_number_option_as_double(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    default_value: f64,
) -> Maybe<f64> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(isolate, options, DirectHandle::<Name>::from_direct_handle(property))
        .to_direct_handle(&raw mut value)
    {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 2. If value is undefined, then
    if is_undefined_object(value.deref_object()) {
        // b. Return default.
        return just::<f64>(default_value);
    }
    // 4. Else if type is "number", then
    // a. Set value to ? ToNumber(value).
    let mut value_num = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, value).to(&raw mut value_num) {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // b. If value is NaN, throw a RangeError exception.
    if is_nan(value_num.deref_3().base) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args::<String>(
                    Isolate::factory(isolate),
                    MessageTemplate::PropertyValueOutOfRange,
                    property,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 7. Return value.
    just_move::<f64>(Object::number_value(value_num.deref_3()))
}
