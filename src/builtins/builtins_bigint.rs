// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-bigint.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, ShouldThrow, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_2, assign_return_failure_on_exception_4, return_result_or_failure_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_bigint, is_js_primitive_wrapper, is_js_receiver};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_objects::{JSPrimitiveWrapper, JSReceiver};
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::ReadOnlyRoots;

impl CppBuiltin {
    pub unsafe fn BigIntConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::BigInt);
    if !is_undefined(args.new_target().deref_heap_object()) {
        // [[Construct]]
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::NotConstructor,
                    FactoryBase::<Factory>::bigint_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    // [[Call]]
    let mut value = args.at_or_undefined(isolate, 1);
    if is_js_receiver(value.deref_object()) {
        if !JSReceiver::to_primitive_handle(
            isolate,
            cast::<Handle<Object>, Handle<JSReceiver>, JSReceiver, Object>(value),
            ToPrimitiveHint::Number,
        )
        .to(&raw mut value)
        {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    if is_number(value.deref_object()) {
        let mut result = Handle::<BigInt>::new();
        if !BigInt::from_number(isolate, DirectHandle::<Object>::from_handle(value)).to(&raw mut result) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    } else {
        let mut result = Handle::<BigInt>::new();
        if !BigInt::from_object_handle(isolate, value).to(&raw mut result) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
}

impl CppBuiltin {
    pub unsafe fn BigIntAsUintN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_as_uint_n(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_as_uint_n(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = args.at_or_undefined(isolate, 1);
    let bigint_obj = args.at_or_undefined(isolate, 2);
    let mut bits = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut bits,
        Object::to_index_handle(isolate, bits_obj, MessageTemplate::InvalidIndex),
        isolate
    );
    let mut bigint = DirectHandle::<BigInt>::new();
    assign_return_failure_on_exception_2!(&raw mut bigint, BigInt::from_object_handle(isolate, bigint_obj), isolate);
    let mut result = DirectHandle::<BigInt>::new();
    if !BigInt::as_uint_n(isolate, rt::f64_to_usize(Object::number_value_object(bits.deref_object())), bigint)
        .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn BigIntAsIntN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_as_int_n(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_as_int_n(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = args.at_or_undefined(isolate, 1);
    let bigint_obj = args.at_or_undefined(isolate, 2);
    let mut bits = DirectHandle::<Object>::new();
    assign_return_failure_on_exception_2!(
        &raw mut bits,
        Object::to_index_handle(isolate, bits_obj, MessageTemplate::InvalidIndex),
        isolate
    );
    let mut bigint = DirectHandle::<BigInt>::new();
    assign_return_failure_on_exception_2!(&raw mut bigint, BigInt::from_object_handle(isolate, bigint_obj), isolate);
    TaggedObject::from_tagged_impl(
        BigInt::as_int_n(isolate, rt::f64_to_usize(Object::number_value_object(bits.deref_object())), bigint)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn this_bigint_value(
    isolate: *mut Isolate,
    value: Handle<Object>,
    caller: *const i8,
) -> MaybeHandle<BigInt> {
    // 1. If Type(value) is BigInt, return value.
    if is_bigint(value.deref_object()) {
        return MaybeHandle::from_handle::<BigInt>(cast::<Handle<Object>, Handle<BigInt>, BigInt, Object>(value));
    }
    // 2. If Type(value) is Object and value has a [[BigIntData]] internal slot:
    if is_js_primitive_wrapper(value.deref_object()) {
        // 2a. Assert: value.[[BigIntData]] is a BigInt value.
        // 2b. Return value.[[BigIntData]].
        let data = JSPrimitiveWrapper::value(
            cast::<TaggedObject, Tagged<JSPrimitiveWrapper>, JSPrimitiveWrapper, Object>(value.deref_object()).arrow(),
        )
        .base;
        if is_bigint(data) {
            return MaybeHandle::from_handle::<BigInt>(handle::<Tagged<BigInt>, BigInt>(
                cast::<TaggedObject, Tagged<BigInt>, BigInt, Object>(data),
                isolate,
            ));
        }
    }
    // 3. Throw a TypeError exception.
    Isolate::throw(isolate, TaggedObject::from_tagged_impl(Factory::new_type_error_with_args_and_args_internalized_string_string(Isolate::factory(isolate), MessageTemplate::NotGeneric, FactoryBase::<Factory>::new_string_from_ascii_checked(Isolate::factory(isolate) as *mut FactoryBase<Factory>, caller, AllocationType::Young), FactoryBase::<Factory>::bigint_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>)).deref().base.base), std::ptr::null_mut::<MessageLocation>(), false);
    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
}

pub unsafe fn bigint_to_string_impl(
    receiver: Handle<Object>,
    radix: Handle<Object>,
    isolate: *mut Isolate,
    builtin_name: *const i8,
) -> TaggedObject {
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = DirectHandle::<BigInt>::new();
    assign_return_failure_on_exception_2!(&raw mut x, this_bigint_value(isolate, receiver, builtin_name), isolate);
    // 2. If radix is not present, let radixNumber be 10.
    // 3. Else if radix is undefined, let radixNumber be 10.
    let mut radix_number: i32 = 10;
    if !is_undefined_object(radix.deref_object()) {
        // 4. Else, let radixNumber be ? ToInteger(radix).
        let mut radix_double = 0.0f64;
        assign_return_failure_on_exception_4!(
            &raw mut radix_double,
            Object::integer_value_handle(isolate, radix),
            isolate
        );
        // 5. If radixNumber < 2 or radixNumber > 36, throw a RangeError exception.
        if radix_double < 2.0 || radix_double > 36.0 {
            return Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::ToRadixFormatRange)
                        .deref()
                        .base
                        .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        radix_number = rt::f64_to_i32(radix_double);
    }
    // Return the String representation of this Number value using the radix
    // specified by radixNumber.
    let mut result = Handle::<String>::new();
    if !BigInt::to_string(isolate, x, radix_number, ShouldThrow::ThrowOnError).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name: *const i8 = c"BigInt.prototype.toLocaleString".as_ptr();
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = Handle::<BigInt>::new();
    if !this_bigint_value(isolate, Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(args.receiver()), method_name)
        .to(&raw mut x)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return_result_or_failure_2!(
        Intl::number_to_locale_string(
            isolate,
            Handle::<Object>::from_handle::<BigInt>(x),
            DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 1)),
            DirectHandle::<Object>::from_handle(args.at_or_undefined(isolate, 2)),
            method_name
        ),
        isolate
    );
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let radix = args.at_or_undefined(isolate, 1);
    bigint_to_string_impl(
        Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(args.receiver()),
        radix,
        isolate,
        c"BigInt.prototype.toString".as_ptr(),
    )
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeValueOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_value_of(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_value_of(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = Handle::<BigInt>::new();
    if !this_bigint_value(
        isolate,
        Handle::<Object>::from_handle::<UnionHeapNumberBigInt>(args.receiver()),
        c"BigInt.prototype.valueOf".as_ptr(),
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}
