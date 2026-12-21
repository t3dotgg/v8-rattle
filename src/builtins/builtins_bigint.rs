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
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_4, return_result_or_failure, return_result_or_failure_2,
    return_result_or_failure_6, throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2, handle};
use crate::src::handles::maybe_handles::MaybeHandle;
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
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

impl CppBuiltin {
    pub unsafe fn BigIntConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_constructor(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_constructor(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.count_usage(UseCounterFeature::BigInt);
    if !is_undefined(args.new_target().deref_heap_object()) {
        // [[Construct]]
        throw_new_error_return_failure!(
            isolate,
            new_type_error_with_args_internalized_string(
                MessageTemplate::NotConstructor,
                isolate.factory().bigint_string()
            )
        );
    }
    // [[Call]]
    let mut value = args.at_or_undefined(isolate, 1);
    if is_js_receiver(value.deref_object()) {
        if !JSReceiver::to_primitive_handle(isolate, cast::<JSReceiver, Object, _, _>(value), ToPrimitiveHint::Number)
            .to_2(value.p())
        {
            rt::dcheck!(isolate.has_exception());
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    if is_number(value.deref_object()) {
        return_result_or_failure!(isolate, BigInt::from_number(isolate, DirectHandle::from_handle(value)), BigInt);
    } else {
        return_result_or_failure!(isolate, BigInt::from_object_handle(isolate, value), BigInt);
    }
}

impl CppBuiltin {
    pub unsafe fn BigIntAsUintN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_as_uint_n(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_as_uint_n(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = args.at_or_undefined(isolate, 1);
    let bigint_obj = args.at_or_undefined(isolate, 2);
    let mut bits = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        bits.p(),
        Object::to_index_handle(isolate, bits_obj, MessageTemplate::InvalidIndex)
    );
    let mut bigint = <DirectHandle<BigInt>>::new();
    assign_return_failure_on_exception_2!(isolate, bigint.p(), BigInt::from_object_handle(isolate, bigint_obj));
    return_result_or_failure_6!(
        isolate,
        BigInt::as_uint_n(isolate, rt::f64_to_usize(Object::number_value_object(bits.deref_object())), bigint)
    );
}

impl CppBuiltin {
    pub unsafe fn BigIntAsIntN(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_as_int_n(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_as_int_n(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let bits_obj = args.at_or_undefined(isolate, 1);
    let bigint_obj = args.at_or_undefined(isolate, 2);
    let mut bits = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_failure_on_exception_4!(
        isolate,
        bits.p(),
        Object::to_index_handle(isolate, bits_obj, MessageTemplate::InvalidIndex)
    );
    let mut bigint = <DirectHandle<BigInt>>::new();
    assign_return_failure_on_exception_2!(isolate, bigint.p(), BigInt::from_object_handle(isolate, bigint_obj));
    TaggedObject::from_tagged_impl(
        BigInt::as_int_n(isolate, rt::f64_to_usize(Object::number_value_object(bits.deref_object())), bigint)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn this_bigint_value(isolate: Ptr<Isolate>, value: Handle<Object>, caller: Ptr<i8>) -> MaybeHandle<BigInt> {
    // 1. If Type(value) is BigInt, return value.
    if is_bigint(value.deref_object()) {
        return MaybeHandle::from_handle(cast::<BigInt, Object, _, Handle_2<BigInt>>(value));
    }
    // 2. If Type(value) is Object and value has a [[BigIntData]] internal slot:
    if is_js_primitive_wrapper(value.deref_object()) {
        // 2a. Assert: value.[[BigIntData]] is a BigInt value.
        // 2b. Return value.[[BigIntData]].
        let data = cast::<JSPrimitiveWrapper, Object, _, Tagged<JSPrimitiveWrapper>>(value.deref_object()).value().base;
        if is_bigint(data) {
            return MaybeHandle::from_handle(handle::<_, Handle_2<BigInt>>(
                cast::<BigInt, Object, _, Tagged<BigInt>>(data),
                isolate,
            ));
        }
    }
    // 3. Throw a TypeError exception.
    isolate.throw(
        TaggedObject::from_tagged_impl(
            isolate
                .factory()
                .new_type_error_with_2_args_internalized_string_string(
                    MessageTemplate::NotGeneric,
                    isolate.factory().new_string_from_ascii_checked(caller, AllocationType::Young),
                    isolate.factory().bigint_string(),
                )
                .deref()
                .base
                .base,
        ),
        Ptr::null(),
        false,
    );
    return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
}

pub unsafe fn bigint_to_string_impl(
    receiver: Handle<Object>,
    radix: Handle<Object>,
    isolate: Ptr<Isolate>,
    builtin_name: Ptr<i8>,
) -> TaggedObject {
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = <DirectHandle<BigInt>>::new();
    assign_return_failure_on_exception_2!(isolate, x.p(), this_bigint_value(isolate, receiver, builtin_name));
    // 2. If radix is not present, let radixNumber be 10.
    // 3. Else if radix is undefined, let radixNumber be 10.
    let mut radix_number: i32 = 10;
    if !is_undefined_object(radix.deref_object()) {
        // 4. Else, let radixNumber be ? ToInteger(radix).
        let mut radix_double = 0.0f64;
        assign_return_failure_on_exception!(isolate, radix_double.p(), Object::integer_value_handle(isolate, radix));
        // 5. If radixNumber < 2 or radixNumber > 36, throw a RangeError exception.
        if radix_double < 2.0 || radix_double > 36.0 {
            throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::ToRadixFormatRange));
        }
        radix_number = rt::f64_to_i32(radix_double);
    }
    // Return the String representation of this Number value using the radix
    // specified by radixNumber.
    return_result_or_failure!(isolate, BigInt::to_string(isolate, x, radix_number, ShouldThrow::ThrowOnError), String);
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_to_locale_string(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let method_name = c"BigInt.prototype.toLocaleString".p();
    // 1. Let x be ? thisBigIntValue(this value).
    let mut x = Handle_2::<BigInt>::new();
    assign_return_failure_on_exception!(
        isolate,
        x.p(),
        this_bigint_value(isolate, Handle::from_handle_js_any(args.receiver()), method_name)
    );
    return_result_or_failure_2!(
        isolate,
        Intl::number_to_locale_string(
            isolate,
            Handle::from_handle(x),
            DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
            DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
            method_name
        )
    );
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_to_string(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_to_string(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let radix = args.at_or_undefined(isolate, 1);
    bigint_to_string_impl(Handle::from_handle_js_any(args.receiver()), radix, isolate, c"BigInt.prototype.toString".p())
}

impl CppBuiltin {
    pub unsafe fn BigIntPrototypeValueOf(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args_object = Ptr::new(args_object);
        let isolate = Ptr::new(isolate);
        rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_bigint_prototype_value_of(args, isolate).ptr()
    }
}

pub unsafe fn builtin_impl_bigint_prototype_value_of(args: BuiltinArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    return_result_or_failure!(
        isolate,
        this_bigint_value(isolate, Handle::from_handle_js_any(args.receiver()), c"BigInt.prototype.valueOf".p()),
        BigInt
    );
}
