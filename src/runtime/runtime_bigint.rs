// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-bigint.cc

use crate::include::v8_maybe::Maybe;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::{ArgumentsType, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception, maybe_return};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_bigint, is_js_receiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{ComparisonResult, Object, comparison_result_to_bool};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_bigint_compare_to_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_compare_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_number_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(1));
    let rhs = DirectHandle::<Object>::from_handle(args.at::<Object>(2));
    let result = comparison_result_to_bool(Operation::operation(mode as u8), BigInt::compare_to_number(lhs, rhs));
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_bigint_compare_to_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_compare_to_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_string_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(1));
    let rhs = DirectHandle::<String>::from_handle(args.at::<String>(2));
    let maybe_result = BigInt::compare_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    let result = comparison_result_to_bool(
        Operation::operation(mode as u8),
        Maybe::<ComparisonResult>::from_just(&raw const maybe_result),
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_bigint_equal_to_bigint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_equal_to_bigint_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_bigint_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let lhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(1));
    let result = BigInt::equal_to_bigint(lhs.deref(), rhs.deref());
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_bigint_equal_to_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_equal_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_number_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let lhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = BigInt::equal_to_number(lhs, rhs);
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_bigint_equal_to_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_equal_to_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_string_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::<String>::from_handle(args.at::<String>(1));
    let maybe_result = BigInt::equal_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::from_just(&raw const maybe_result),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_bigint_to_number(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_to_number_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(0));
    BigInt::to_number(isolate, x).deref_3().base
}

pub unsafe fn runtime_to_bigint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_to_bigint_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let mut result = DirectHandle::<BigInt>::new();
    if !BigInt::from_object_direct_handle(isolate, x).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_to_bigint_convert_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_to_bigint_convert_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_convert_number_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    if is_js_receiver(x.deref_object()) {
        assign_return_failure_on_exception!(
            &raw mut x,
            JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(x),
                ToPrimitiveHint::Number
            ),
            isolate
        );
    }
    if is_number(x.deref_object()) {
        let mut result = Handle::<BigInt>::new();
        if !BigInt::from_number(isolate, x).to(&raw mut result) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    } else {
        let mut result = DirectHandle::<BigInt>::new();
        if !BigInt::from_object_direct_handle(isolate, x).to(&raw mut result) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        return TaggedObject::from_tagged_impl(result.deref().base.base);
    }
}

pub unsafe fn runtime_bigint_exponentiate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_exponentiate_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_exponentiate_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left_obj = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let right_obj = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    if !is_bigint(left_obj.deref_object()) || !is_bigint(right_obj.deref_object()) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error(Isolate::factory(isolate), MessageTemplate::BigIntMixedTypes).deref().base.base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let left = cast::<DirectHandle<Object>, DirectHandle<BigInt>, BigInt, Object>(left_obj);
    let right = cast::<DirectHandle<Object>, DirectHandle<BigInt>, BigInt, Object>(right_obj);
    let mut result = DirectHandle::<BigInt>::new();
    if !BigInt::exponentiate(isolate, left, right).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_bigint_unary_op(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_bigint_unary_op_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_unary_op_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<BigInt>::from_handle(args.at::<BigInt>(0));
    let opcode = args.smi_value_at(1);
    let op = Operation::operation(opcode as u8);
    let result: MaybeDirectHandle<BigInt> = match op {
        Operation::BitwiseNot => BigInt::bitwise_not(isolate, x),
        Operation::Negate => MaybeDirectHandle::<BigInt>::from_handle::<BigInt>(BigInt::unary_minus(isolate, x)),
        Operation::Increment => MaybeDirectHandle::<BigInt>::from_maybe_handle(BigInt::increment(isolate, x)),
        Operation::Decrement => MaybeDirectHandle::<BigInt>::from_maybe_handle(BigInt::decrement(isolate, x)),
        _ => unreachable!(),
    };
    let mut result_2 = DirectHandle::<BigInt>::new();
    if !result.to(&raw mut result_2) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result_2.deref().base.base);
}
