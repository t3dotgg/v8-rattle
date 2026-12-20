// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number.cc

use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::src::base::vector::base_ArrayVector_T_243_ac2ff;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_5390d,
    internal_handle_T_Isolate_ptr_72_a2e4f,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::numbers::conversions::{
    DoubleToExponentialStringView, DoubleToFixedStringView, DoubleToPrecisionStringView, kDoubleToExponentialMaxChars,
    kDoubleToFixedMaxChars, kDoubleToPrecisionMaxChars, kMaxFractionDigits,
};
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::heap_object::IsJSPrimitiveWrapper;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::JSPrimitiveWrapper;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::string::{InternalizedString, String_};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

// -----------------------------------------------------------------------------
// ES6 section 20.1 Number Objects

/// ES6 section 20.1.3.2 Number.prototype.toExponential ( fractionDigits )
pub unsafe fn Builtin_Impl_NumberPrototypeToExponential(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let fraction_digits = args.atOrUndefined(isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.internal_op_deref_const_1a7e3()) {
        value = DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
            JSPrimitiveWrapper::value(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSPrimitiveWrapper>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kNotGeneric,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Number.prototype.toExponential".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase::<Factory>::internal_Number_string_0815f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    let isolate_3 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(
        &Object::IntegerValue_Object_Handle(isolate, fraction_digits),
        &raw mut fraction_digits_number,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    if isnan_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).NaN_string().base.base.base,
        );
    }
    if isinf_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            (if value_number < 0.0 {
                ReadOnlyRoots::new_Isolate_ptr(isolate).minus_Infinity_string()
            } else {
                ReadOnlyRoots::new_Isolate_ptr(isolate).Infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    if fraction_digits_number < 0.0 || fraction_digits_number > kMaxFractionDigits as f64 {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kNumberFormatRange,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toExponential()".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let f: i32 = if IsUndefined(args.atOrUndefined(isolate, 1).internal_op_deref_const_2e33d()) {
        -1
    } else {
        rt::f64_to_i32(fraction_digits_number)
    };
    rt::local!(chars, [i8; kDoubleToExponentialMaxChars as usize]);
    let buffer = base_ArrayVector_T_243_ac2ff::<i8, 108>(chars);
    let str_ = DoubleToExponentialStringView(value_number, f, buffer);
    let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToExponential(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
pub unsafe fn Builtin_Impl_NumberPrototypeToFixed(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let fraction_digits = args.atOrUndefined(isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.internal_op_deref_const_1a7e3()) {
        value = DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
            JSPrimitiveWrapper::value(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSPrimitiveWrapper>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kNotGeneric,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Number.prototype.toFixed".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase::<Factory>::internal_Number_string_0815f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    let isolate_3 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(
        &Object::IntegerValue_Object_Handle(isolate, fraction_digits),
        &raw mut fraction_digits_number,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // Check if the {fraction_digits} are in the supported range.
    if fraction_digits_number < 0.0 || fraction_digits_number > kMaxFractionDigits as f64 {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_4),
                    message_template::kNumberFormatRange,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"toFixed() digits".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    if isnan_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).NaN_string().base.base.base,
        );
    }
    if isinf_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            (if value_number < 0.0 {
                ReadOnlyRoots::new_Isolate_ptr(isolate).minus_Infinity_string()
            } else {
                ReadOnlyRoots::new_Isolate_ptr(isolate).Infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    rt::local!(chars, [i8; kDoubleToFixedMaxChars as usize]);
    let buffer = base_ArrayVector_T_243_ac2ff::<i8, 123>(chars);
    let str_ = DoubleToFixedStringView(value_number, rt::f64_to_i32(fraction_digits_number), buffer);
    let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToFixed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.1.3.3 Number.prototype.toFixed ( fractionDigits )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToFixed(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
pub unsafe fn Builtin_Impl_NumberPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Number.prototype.toLocaleString".as_ptr();
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kNumberToLocaleString);
    let mut value = args.at::<Object>(0);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.internal_op_deref_const_2e33d()) {
        value = Handle::<Object>::new_T_172::<JSAny>(internal_handle_T_Isolate_ptr_72_a2e4f::<JSAny>(
            JSPrimitiveWrapper::value(
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSPrimitiveWrapper>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        ));
    }
    // 1. Let x be ? thisNumberValue(this value)
    if !IsNumber(value.internal_op_deref_const_2e33d()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kNotGeneric,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    FactoryBase::<Factory>::internal_Number_string_0815f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !Intl::NumberToLocaleString(
        isolate,
        value,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.1.3.4 Number.prototype.toLocaleString ( [ r1 [ , r2 ] ] )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
pub unsafe fn Builtin_Impl_NumberPrototypeToPrecision(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let precision = args.atOrUndefined(isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.internal_op_deref_const_1a7e3()) {
        value = DirectHandle::<Object>::new_T_669::<JSAny>(internal_direct_handle_T_Isolate_ptr_140_5390d::<JSAny>(
            JSPrimitiveWrapper::value(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSPrimitiveWrapper>(
                    value,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.internal_op_deref_const_1a7e3()) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, InternalizedString>(
                    Isolate::factory(isolate_2),
                    message_template::kNotGeneric,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Number.prototype.toPrecision".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase::<Factory>::internal_Number_string_0815f(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
    // If no {precision} was specified, just return ToString of {value}.
    if IsUndefined(precision.internal_op_deref_const_2e33d()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                value,
                number_cache_mode::kBoth,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        );
    }
    // Convert the {precision} to an integer first.
    let mut precision_number = 0.0f64;
    let isolate_3 = isolate;
    if !Maybe::<f64>::v8_To_T_const_78c1d(
        &Object::IntegerValue_Object_Handle(isolate, precision),
        &raw mut precision_number,
    ) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    if isnan_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).NaN_string().base.base.base,
        );
    }
    if isinf_f64(value_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            (if value_number < 0.0 {
                ReadOnlyRoots::new_Isolate_ptr(isolate).minus_Infinity_string()
            } else {
                ReadOnlyRoots::new_Isolate_ptr(isolate).Infinity_string()
            })
            .base
            .base
            .base,
        );
    }
    if precision_number < 1.0 || precision_number > kMaxFractionDigits as f64 {
        let isolate_4 = isolate;
        return Isolate::Throw(
            isolate_4,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_4), message_template::kToPrecisionFormatRange)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(chars, [i8; kDoubleToPrecisionMaxChars as usize]);
    let buffer = base_ArrayVector_T_243_ac2ff::<i8, 108>(chars);
    let str_ = DoubleToPrecisionStringView(value_number, rt::f64_to_i32(precision_number), buffer);
    let result = DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            str_,
            allocation_type::kYoung,
        ),
    );
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToPrecision(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.1.3.5 Number.prototype.toPrecision ( precision )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToPrecision(args, isolate).base.ptr()
    }
}
