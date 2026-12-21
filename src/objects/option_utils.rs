// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/option-utils.cc, src/objects/option-utils.h

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, New, just, just_copy, nothing};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::span::span;
use crate::lib::string_view::string_view;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_5, maybe_return, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::numbers::conversions::fast_d2_i;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::js_number_format::UseGrouping;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, is_nan};
use crate::src::objects::oddball_predicates::{is_true_object, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::Number;
use rt::{Place as _, Ptr, Text as _};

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
pub unsafe fn get_string_option_string_view<T: Copy>(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: Ptr<i8>,
    str_values: span<string_view>,
    enum_values: span<T>,
    default_value: optional_2<T>,
) -> Maybe<T>
where
    Maybe<T>: New,
{
    // DCHECK_EQ(str_values.size(), enum_values.size());
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = <DirectHandle<String>>::new();
    let found = get_string_option(isolate, options, property, method_name, found_string.p());
    maybe_return!(found, nothing::<T>());
    // 2. d. if values is not undefined, then

    if found.from_just() {
        for i in 0..str_values.size() {
            if found_string.is_equal_to_string_view_with_isolate(*str_values.index(i), isolate) {
                return just_copy(*enum_values.index(i));
            }
        }
    } else if default_value.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just_copy(*default_value.value_mut());
    }
    // For the error
    if found_string.is_null() {
        found_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().undefined_string());
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
    );
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_range_error_with_3_args_string_direct_handle(
                    MessageTemplate::ValueOutOfRange,
                    found_string,
                    method_str,
                    property,
                )
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    return nothing::<T>();
}

pub unsafe fn get_string_option_string_view_2<T: Copy>(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: Ptr<i8>,
    str_values: span<string_view>,
    enum_values: span<T>,
    default_value: optional_3<T>,
) -> Maybe<T>
where
    Maybe<T>: New,
{
    // DCHECK_EQ(str_values.size(), enum_values.size());
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = <DirectHandle<String>>::new();
    let found = get_string_option(isolate, options, property, method_name, found_string.p());
    maybe_return!(found, nothing::<T>());
    // 2. d. if values is not undefined, then

    if found.from_just() {
        for i in 0..str_values.size() {
            if found_string.is_equal_to_string_view_with_isolate(*str_values.index(i), isolate) {
                return just_copy(*enum_values.index(i));
            }
        }
    } else if default_value.base.has_value() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just_copy(*default_value.value_mut());
    }
    // For the error
    if found_string.is_null() {
        found_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().undefined_string());
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
    );
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_range_error_with_3_args_string_direct_handle(
                    MessageTemplate::ValueOutOfRange,
                    found_string,
                    method_str,
                    property,
                )
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    return nothing::<T>();
}

pub unsafe fn get_string_option_2_string_views(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: Ptr<i8>,
    str_values: span<string_view>,
    enum_values: span<string_view>,
    default_value: optional_3<string_view>,
) -> Maybe<string_view> {
    // DCHECK_EQ(str_values.size(), enum_values.size());
    // 1. Let value be ? Get(options, property).
    // 2. c. Let value be ? ToString(value).

    let mut found_string = <DirectHandle<String>>::new();
    let found = get_string_option(isolate, options, property, method_name, found_string.p());
    maybe_return!(found, nothing::<string_view>());
    // 2. d. if values is not undefined, then

    if found.from_just() {
        for i in 0..str_values.size() {
            if found_string.is_equal_to_string_view_with_isolate(*str_values.index(i), isolate) {
                return just_copy(*enum_values.index(i));
            }
        }
    } else if default_value.base.has_value_2() {
        // 2. If value is undefined, then
        // a. If default is required, throw a RangeError exception.
        // (done in branch below)
        // b. Return default.
        return just_copy(*default_value.value_mut_2());
    }
    // For the error
    if found_string.is_null() {
        found_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().undefined_string());
    }
    // 2. d. i. If values does not contain an element equal to value,
    // throw a range_error exception.
    let method_str = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
    );
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_range_error_with_3_args_string_direct_handle(
                    MessageTemplate::ValueOutOfRange,
                    found_string,
                    method_str,
                    property,
                )
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    return nothing::<string_view>();
}

/// A helper template to get string from option into a enum.
/// The enum in the enum_values is the corresponding value to the strings
/// in the str_values. If the option does not contains name,
/// default_value will be return.
pub unsafe fn get_string_or_boolean_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: Ptr<i8>,
    method: Ptr<i8>,
    str_values: span<string_view>,
    enum_values: span<UseGrouping>,
    true_value: UseGrouping,
    false_value: UseGrouping,
    fallback_value: UseGrouping,
) -> Maybe<UseGrouping> {
    // DCHECK_EQ(str_values.size(), enum_values.size());
    let factory = isolate.factory();
    let property_str =
        <DirectHandle<String>>::from_handle(factory.new_string_from_ascii_checked(property, AllocationType::Young));
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !Object::get_property_or_element(
        isolate,
        DirectHandle::from_direct_handle_js_receiver(options),
        DirectHandle::from_direct_handle(property_str),
    )
    .to_direct_handle(value.p())
    {
        // DCHECK((isolate)->has_exception());
        return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
    }
    // 2. If value is undefined, then return fallback.
    if is_undefined_object(value.deref_object()) {
        return just_copy(fallback_value);
    }
    // 3. If value is true, then return trueValue.
    if is_true_object(value.deref_object()) {
        return just_copy(true_value);
    }
    // 4. Let valueBoolean be ToBoolean(value).
    let value_boolean = Object::boolean_value(value.deref_object(), isolate);
    // 5. If valueBoolean is false, then return valueBoolean.
    if !value_boolean {
        return just_copy(false_value);
    }
    let mut value_str = <DirectHandle<String>>::new();
    // 6. Let value be ? ToString(value).
    if !Object::to_string_object_direct_handle(isolate, value).to(value_str.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
    }
    // 7. If value is *"true"* or *"false"*, return _fallback_.
    if String::equals_isolate(isolate, value_str, DirectHandle::from_handle_internalized_string(factory.true_string()))
        || String::equals_isolate(
            isolate,
            value_str,
            DirectHandle::from_handle_internalized_string(factory.false_string()),
        )
    {
        return just_copy(fallback_value);
    }
    // 8. If values does not contain an element equal to _value_, throw a
    // *range_error* exception.
    // 9. Return value.
    for i in 0..str_values.size() {
        if value_str.is_equal_to_string_view_with_isolate(*str_values.index(i), isolate) {
            return just_copy(*enum_values.index(i));
        }
    }
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_range_error_with_3_args_object(
                    MessageTemplate::ValueOutOfRange,
                    value,
                    factory.new_string_from_ascii_checked(method, AllocationType::Young),
                    property_str,
                )
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    return Maybe::<UseGrouping>::from_null_maybe_type_use_grouping(NULL_MAYBE);
}

/// https://tc39.es/ecma262/#sec-getoptionsobject
/// https://tc39.es/ecma402/#sec-getoptionsobject
pub unsafe fn get_options_object(
    isolate: Ptr<Isolate>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if is_undefined_object(options.deref_object()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::from_handle::<JSObject, _>(isolate.factory().new_js_object_with_null_proto());
    }
    // 2. If Type(options) is Object, then
    if is_js_receiver(options.deref_object()) {
        // a. Return options.
        return MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(options));
    }
    // 3. Throw a TypeError exception.
    throw_new_error!(isolate, new_type_error(MessageTemplate::InvalidArgument));
}

/// https://tc39.es/ecma402/#sec-coerceoptionstoobject
pub unsafe fn coerce_options_to_object(
    isolate: Ptr<Isolate>,
    mut options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSReceiver> {
    // 1. If options is undefined, then
    if is_undefined_object(options.deref_object()) {
        // a. Return ! ObjectCreate(null).
        return MaybeDirectHandle::from_handle::<JSObject, _>(isolate.factory().new_js_object_with_null_proto());
    }
    // 2. Return ? ToObject(options).
    if !Object::to_object_object_direct_handle(isolate, options, method_name).to_js_receiver_object(options.p()) {
        rt::dcheck!(isolate.has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    MaybeDirectHandle::from_direct_handle(cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(options))
}

pub unsafe fn get_string_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: Ptr<i8>,
    result: Ptr<DirectHandle<String>>,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        value.p(),
        Object::get_property_or_element(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(options),
            DirectHandle::from_direct_handle(property)
        )
    );
    if is_undefined_object(value.deref_object()) {
        return just(false);
    }
    // 2. c. Let value be ? ToString(value).
    let mut value_str = <DirectHandle<String>>::new();
    if !Object::to_string_object_direct_handle(isolate, value).to(value_str.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
    }
    // 2. d. if values is not undefined, then
    // Skip: this overload is only for when values is undefined

    // 2. e. return value
    *result.m() = value_str;
    just(true)
}

pub unsafe fn get_bool_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    method_name: Ptr<i8>,
    result: Ptr<bool>,
) -> Maybe<bool> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        value.p(),
        Object::get_property_or_element(
            isolate,
            DirectHandle::from_direct_handle_js_receiver(options),
            DirectHandle::from_direct_handle(property)
        )
    );
    // 2. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // 2. b. i. Let value be ToBoolean(value).
        *result.m() = Object::boolean_value(value.deref_object(), isolate);
        // 2. e. return value
        return just(true);
    }
    just(false)
}

/// https://tc39.es/ecma402/#sec-defaultnumberoption
pub unsafe fn default_number_option(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
    min: i32,
    max: i32,
    fallback: i32,
    property: DirectHandle<String>,
) -> Maybe<i32> {
    // 2. Else, return fallback.
    if is_undefined_object(value.deref_object()) {
        return just_copy(fallback);
    }
    // 1. If value is not undefined, then
    // a. Let value be ? ToNumber(value).
    let mut value_num = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, value).to_direct_handle_ptr(value_num.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // DCHECK(IsNumber(*value_num));
    // b. If value is NaN or less than minimum or greater than maximum, throw a
    // range_error exception.
    if is_nan(value_num.deref().base)
        || Object::number_value(value_num.deref()) < min as f64
        || Object::number_value(value_num.deref()) > max as f64
    {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_direct_handle(MessageTemplate::PropertyValueOutOfRange, property)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // The max and min arguments are integers and the above check makes
    // sure that we are within the integer range making this double to
    // int conversion safe.
    //
    // c. Return floor(value).
    just(fast_d2_i(rt::math::floor(Object::number_value(value_num.deref()))))
}

/// https://tc39.es/ecma402/#sec-getnumberoption
pub unsafe fn get_number_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    min: i32,
    max: i32,
    fallback: i32,
) -> Maybe<i32> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(isolate, options, DirectHandle::from_direct_handle(property))
        .to_direct_handle(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<i32>::from_null_maybe_type_i32(NULL_MAYBE);
    }
    // Return ? DefaultNumberOption(value, minimum, maximum, fallback).
    default_number_option(isolate, value, min, max, fallback, property)
}

/// https://tc39.es/ecma262/#sec-getoption while type is "number"
pub unsafe fn get_number_option_as_double(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    property: DirectHandle<String>,
    default_value: f64,
) -> Maybe<f64> {
    // 1. Let value be ? Get(options, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(isolate, options, DirectHandle::from_direct_handle(property))
        .to_direct_handle(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 2. If value is undefined, then
    if is_undefined_object(value.deref_object()) {
        // b. Return default.
        return just_copy(default_value);
    }
    // 4. Else if type is "number", then
    // a. Set value to ? ToNumber(value).
    let mut value_num = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, value).to_direct_handle_ptr(value_num.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // b. If value is NaN, throw a RangeError exception.
    if is_nan(value_num.deref().base) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_direct_handle(MessageTemplate::PropertyValueOutOfRange, property)
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 7. Return value.
    just(Object::number_value(value_num.deref()))
}
