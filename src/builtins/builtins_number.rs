// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-number.cc

use crate::include::v8_maybe::Maybe_f64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::src::base::vector::{ArrayVector_i8_108, ArrayVector_i8_123};
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_Object, direct_handle_JSAny, handle_JSAny,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::numbers::conversions::{
    DoubleToExponentialStringView, DoubleToFixedStringView, DoubleToPrecisionStringView, kMaxFractionDigits,
};
use crate::src::objects::casting::{Cast_JSPrimitiveWrapper_Object_Handle, Cast_f1cd};
use crate::src::objects::heap_object::IsJSPrimitiveWrapper;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::JSPrimitiveWrapper;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Builtin_Impl_NumberPrototypeToExponential(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 0));
    let fraction_digits = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.op_deref()) {
        value = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
            JSPrimitiveWrapper::value(
                Cast_f1cd(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kNotGeneric,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Number.prototype.toExponential".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase_Factory::Number_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.op_deref());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    let isolate___2 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, fraction_digits), &raw mut fraction_digits_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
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
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kNumberFormatRange,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"toExponential()".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let f: i32 = if IsUndefined(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1).op_deref()) {
        -1
    } else {
        rt::f64_to_i32(fraction_digits_number)
    };
    rt::large!(chars, [i8; 108]);
    let buffer = ArrayVector_i8_108(chars);
    let str_ = DoubleToExponentialStringView(value_number, f, buffer);
    let result = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        str_,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToExponential(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToExponential(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberPrototypeToFixed(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 0));
    let fraction_digits = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.op_deref()) {
        value = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
            JSPrimitiveWrapper::value(
                Cast_f1cd(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kNotGeneric,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Number.prototype.toFixed".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase_Factory::Number_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.op_deref());
    // Convert the {fraction_digits} to an integer first.
    let mut fraction_digits_number = 0.0f64;
    let isolate___2 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, fraction_digits), &raw mut fraction_digits_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // Check if the {fraction_digits} are in the supported range.
    if fraction_digits_number < 0.0 || fraction_digits_number > kMaxFractionDigits as f64 {
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate___3),
                    message_template::kNumberFormatRange,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"toFixed() digits".as_ptr(),
                        allocation_type::kYoung,
                    ),
                )
                .op_deref()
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
    rt::large!(chars, [i8; 123]);
    let buffer = ArrayVector_i8_123(chars);
    let str_ = DoubleToFixedStringView(value_number, rt::f64_to_i32(fraction_digits_number), buffer);
    let result = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        str_,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToFixed(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToFixed(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"Number.prototype.toLocaleString".as_ptr();
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kNumberToLocaleString);
    let mut value = BuiltinArguments::at_Object(&raw const args, 0);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.op_deref()) {
        value = Handle_Object::new_JSAny(handle_JSAny(
            JSPrimitiveWrapper::value(
                Cast_JSPrimitiveWrapper_Object_Handle(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
            ),
            isolate,
        ));
    }
    // 1. Let x be ? thisNumberValue(this value)
    if !IsNumber(value.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kNotGeneric,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    FactoryBase_Factory::Number_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !Intl::NumberToLocaleString(
        isolate,
        value,
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_NumberPrototypeToPrecision(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 0));
    let precision = BuiltinArguments::atOrUndefined(&raw const args, isolate, 1);
    // Unwrap the receiver {value}.
    if IsJSPrimitiveWrapper(value.op_deref()) {
        value = DirectHandle_Object::new_JSAny_DirectHandle_JSAny(direct_handle_JSAny(
            JSPrimitiveWrapper::value(
                Cast_f1cd(value, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow().op_arrow(),
            ),
            isolate,
        ));
    }
    if !IsNumber(value.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__6550(
                    Isolate::factory(isolate__),
                    message_template::kNotGeneric,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Number.prototype.toPrecision".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    FactoryBase_Factory::Number_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let value_number = Object::NumberValue_Tagged_Object(value.op_deref());
    // If no {precision} was specified, just return ToString of {value}.
    if IsUndefined(precision.op_deref()) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase_Factory::NumberToString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                value,
                number_cache_mode::kBoth,
            )
            .op_deref()
            .base
            .base,
        );
    }
    // Convert the {precision} to an integer first.
    let mut precision_number = 0.0f64;
    let isolate___2 = isolate;
    if !Maybe_f64::To(&Object::IntegerValue_Object_Handle(isolate, precision), &raw mut precision_number) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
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
        let isolate___3 = isolate;
        return Isolate::Throw(
            isolate___3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate___3), message_template::kToPrecisionFormatRange)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::large!(chars, [i8; 108]);
    let buffer = ArrayVector_i8_108(chars);
    let str_ = DoubleToPrecisionStringView(value_number, rt::f64_to_i32(precision_number), buffer);
    let result = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked_string_view(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        str_,
        allocation_type::kYoung,
    ));
    Tagged_Object::new_TaggedImpl_1_usize(result.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn NumberPrototypeToPrecision(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_NumberPrototypeToPrecision(args, isolate).base.ptr()
    }
}
