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
    Isolate, assign_return_failure_on_exception_4, return_result_or_failure, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, direct_handle_tagged, handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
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
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

/// ES6 section 20.1.3.2 Number.prototype.toExponential ( fractionDigits )
pub unsafe fn builtin_impl_number_prototype_to_exponential(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::from_handle(args.at::<Object>(0));
    let fraction_digits = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
            JSAny,
            TaggedUnion<JSAny, TaggedObject>,
        >(
            JSPrimitiveWrapper::value(
                cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).arrow().arrow().arrow(),
            ),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Number.prototype.toExponential".as_ptr(),
                    AllocationType::Young
                ),
                FactoryBase::number_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    assign_return_failure_on_exception_4!(
        isolate,
        &raw mut fraction_digits_number,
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
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"toExponential()".as_ptr(),
                    AllocationType::Young
                )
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
    let result = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToExponential(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // -----------------------------------------------------------------------------
        // ES6 section 20.1 Number Objects

        // ES6 section 20.1.3.2 Number.prototype.toExponential ( fractionDigits )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_exponential(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
pub unsafe fn builtin_impl_number_prototype_to_fixed(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::from_handle(args.at::<Object>(0));
    let fraction_digits = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
            JSAny,
            TaggedUnion<JSAny, TaggedObject>,
        >(
            JSPrimitiveWrapper::value(
                cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).arrow().arrow().arrow(),
            ),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Number.prototype.toFixed".as_ptr(),
                    AllocationType::Young
                ),
                FactoryBase::number_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    assign_return_failure_on_exception_4!(
        isolate,
        &raw mut fraction_digits_number,
        Object::integer_value_handle(isolate, fraction_digits)
    );
    // Check if the {fraction_digits} are in the supported range.
    if fraction_digits_number < 0.0 || fraction_digits_number > MAX_FRACTION_DIGITS as f64 {
        throw_new_error_return_failure!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::NumberFormatRange,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"toFixed() digits".as_ptr(),
                    AllocationType::Young
                )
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
    let result = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToFixed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_fixed(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
pub unsafe fn builtin_impl_number_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Number.prototype.toLocaleString".as_ptr();
    Isolate::count_usage(isolate, UseCounterFeature::NumberToLocaleString);
    let mut value = args.at::<Object>(0);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = Handle::<Object>::from_handle(handle::<JSAny, TaggedUnion<JSAny, TaggedObject>>(
            JSPrimitiveWrapper::value(
                cast::<JSPrimitiveWrapper, Object, _, Handle<JSPrimitiveWrapper>>(value).arrow().arrow(),
            ),
            isolate,
        ));
    }
    // 1. Let x be ? thisNumberValue(this value)
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    method_name,
                    AllocationType::Young
                ),
                FactoryBase::number_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    return_result_or_failure!(
        isolate,
        Intl::number_to_locale_string(
            isolate,
            value,
            DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
            DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
            method_name
        ),
        String
    );
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
pub unsafe fn builtin_impl_number_prototype_to_precision(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::from_handle(args.at::<Object>(0));
    let precision = args.at_or_undefined(isolate, 1);
    // Unwrap the receiver {value}.
    if is_js_primitive_wrapper(value.deref_object()) {
        value = DirectHandle::<Object>::from_direct_handle_js_any(direct_handle_tagged::<
            JSAny,
            TaggedUnion<JSAny, TaggedObject>,
        >(
            JSPrimitiveWrapper::value(
                cast::<JSPrimitiveWrapper, Object, _, DirectHandle<JSPrimitiveWrapper>>(value).arrow().arrow().arrow(),
            ),
            isolate,
        ));
    }
    if !is_number(value.deref_object()) {
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::NotGeneric,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Number.prototype.toPrecision".as_ptr(),
                    AllocationType::Young
                ),
                FactoryBase::number_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
            )
        );
    }
    let value_number = Object::number_value_object(value.deref_object());
    // If no {precision} was specified, just return ToString of {value}.
    if is_undefined_object(precision.deref_object()) {
        return TaggedObject::from_tagged_impl(
            FactoryBase::number_to_string_with_number(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value,
                NumberCacheMode::Both,
            )
            .deref()
            .base
            .base,
        );
    }
    // Convert the {precision} to an integer first.
    let mut precision_number = 0.0f64;
    assign_return_failure_on_exception_4!(
        isolate,
        &raw mut precision_number,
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
    let result = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        str_,
        AllocationType::Young,
    ));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToPrecision(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_number_prototype_to_precision(args, isolate).base.ptr()
    }
}
