// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::src::base::vector::array_vector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, return_result_or_failure_2, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, direct_handle_tagged, handle};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::numbers::conversions::{
    DOUBLE_TO_EXPONENTIAL_MAX_CHARS, DOUBLE_TO_FIXED_MAX_CHARS, DOUBLE_TO_PRECISION_MAX_CHARS, MAX_FRACTION_DIGITS,
    double_to_exponential_string_view, double_to_fixed_string_view, double_to_precision_string_view,
};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_primitive_wrapper;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::JSPrimitiveWrapper;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

/// ES6 section 20.1.3.2 Number.prototype.toExponential ( fractionDigits )
pub unsafe fn builtin_impl_number_prototype_to_exponential(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(0));
    let fraction_digits = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
            cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).value(),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                isolate
                    .factory()
                    .new_string_from_ascii_checked(c"Number.prototype.toExponential".p(), AllocationType::Young),
                isolate.factory().number_string()
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    assign_return_failure_on_exception!(
        isolate,
        fraction_digits_number.p(),
        Object::integer_value_handle(isolate, fraction_digits)
    );
    if isnan_f64(value_number) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_string().base.base.base);
    }
    if isinf_f64(value_number) {
        return TaggedObject::from_tagged_impl(
            (if value_number < 0.0 {
                ReadOnlyRoots::from_isolate(isolate).minus_infinity_string()
            } else {
                ReadOnlyRoots::from_isolate(isolate).infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    if fraction_digits_number < 0.0 || fraction_digits_number > MAX_FRACTION_DIGITS as f64 {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::NumberFormatRange,
                isolate.factory().new_string_from_ascii_checked(c"toExponential()".p(), AllocationType::Young)
            )
        );
    }
    let f: i32 = if is_undefined_object(args.at_or_undefined(isolate, 1).deref_object()) {
        -1
    } else {
        rt::f64_to_i32(fraction_digits_number)
    };
    rt::local!(chars, [i8; DOUBLE_TO_EXPONENTIAL_MAX_CHARS as usize]);
    let buffer = array_vector(chars);
    let str_ = double_to_exponential_string_view(value_number, f, buffer);
    let result = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked_string_view(str_, AllocationType::Young),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToExponential(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // -----------------------------------------------------------------------------
        // ES6 section 20.1 Number Objects

        // ES6 section 20.1.3.2 Number.prototype.toExponential ( fractionDigits )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_exponential(args, isolate).ptr()
    }
}

/// ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
pub unsafe fn builtin_impl_number_prototype_to_fixed(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(0));
    let fraction_digits = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
            cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).value(),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                isolate.factory().new_string_from_ascii_checked(c"Number.prototype.toFixed".p(), AllocationType::Young),
                isolate.factory().number_string()
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    assign_return_failure_on_exception!(
        isolate,
        fraction_digits_number.p(),
        Object::integer_value_handle(isolate, fraction_digits)
    );
    // Check if the {fraction_digits} are in the supported range.
    if fraction_digits_number < 0.0 || fraction_digits_number > MAX_FRACTION_DIGITS as f64 {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::NumberFormatRange,
                isolate.factory().new_string_from_ascii_checked(c"toFixed() digits".p(), AllocationType::Young)
            )
        );
    }
    if isnan_f64(value_number) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_string().base.base.base);
    }
    if isinf_f64(value_number) {
        return TaggedObject::from_tagged_impl(
            (if value_number < 0.0 {
                ReadOnlyRoots::from_isolate(isolate).minus_infinity_string()
            } else {
                ReadOnlyRoots::from_isolate(isolate).infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    rt::local!(chars, [i8; DOUBLE_TO_FIXED_MAX_CHARS as usize]);
    let buffer = array_vector(chars);
    let str_ = double_to_fixed_string_view(value_number, rt::f64_to_i32(fraction_digits_number), buffer);
    let result = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked_string_view(str_, AllocationType::Young),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToFixed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_fixed(args, isolate).ptr()
    }
}

/// ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
pub unsafe fn builtin_impl_number_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name = c"Number.prototype.toLocaleString".p();
    isolate.count_usage(UseCounterFeature::NumberToLocaleString);
    let mut value = args.at::<Handle<Object>>(0);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = Handle::<Object>::from_handle_js_any(handle(
            cast::<JSPrimitiveWrapper, Object, _, Handle_2<JSPrimitiveWrapper>>(value).value(),
            isolate,
        ));
    }
    // 1. Let x be ? thisNumberValue(this value)
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                isolate.factory().new_string_from_ascii_checked(method_name, AllocationType::Young),
                isolate.factory().number_string()
            )
        );
    }
    return_result_or_failure_2!(
        isolate,
        Intl::number_to_locale_string(
            isolate,
            value,
            DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
            DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
            method_name
        )
    );
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_locale_string(args, isolate).ptr()
    }
}

/// ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
pub unsafe fn builtin_impl_number_prototype_to_precision(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Handle<Object>>(0));
    let precision = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_any(direct_handle_tagged(
            cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).value(),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                isolate
                    .factory()
                    .new_string_from_ascii_checked(c"Number.prototype.toPrecision".p(), AllocationType::Young),
                isolate.factory().number_string()
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // If no {precision} was specified, just return ToString of {value}.
    if is_undefined_object(precision.deref_object()) {
        return TaggedObject::from_tagged_impl(
            isolate.factory().number_to_string_with_number(value, NumberCacheMode::Both).deref().base.base,
        );
    }
    // Convert the {precision} to an integer first.
    let mut precision_number = 0.0f64;
    assign_return_failure_on_exception!(
        isolate,
        precision_number.p(),
        Object::integer_value_handle(isolate, precision)
    );
    if isnan_f64(value_number) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_string().base.base.base);
    }
    if isinf_f64(value_number) {
        return TaggedObject::from_tagged_impl(
            (if value_number < 0.0 {
                ReadOnlyRoots::from_isolate(isolate).minus_infinity_string()
            } else {
                ReadOnlyRoots::from_isolate(isolate).infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    if precision_number < 1.0 || precision_number > MAX_FRACTION_DIGITS as f64 {
        throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::ToPrecisionFormatRange));
    }
    rt::local!(chars, [i8; DOUBLE_TO_PRECISION_MAX_CHARS as usize]);
    let buffer = array_vector(chars);
    let str_ = double_to_precision_string_view(value_number, rt::f64_to_i32(precision_number), buffer);
    let result = <DirectHandle<String>>::from_handle(
        isolate.factory().new_string_from_ascii_checked_string_view(str_, AllocationType::Young),
    );
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToPrecision(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        // ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_precision(args, isolate).ptr()
    }
}
