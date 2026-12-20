// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-bigint.cc

use crate::include::v8_maybe::Maybe;
use crate::src::base::logging::unreachable;
use crate::src::common::globals::ToPrimitiveHint;
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, maybe_return, return_result_or_failure, return_result_or_failure_2,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_bigint, is_js_receiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, comparison_result_to_bool};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_bigint_compare_to_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_compare_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::from_handle(args.at::<BigInt>(1));
    let rhs = DirectHandle::from_handle(args.at::<Object>(2));
    let result = comparison_result_to_bool(Operation::from_raw(mode as u8), BigInt::compare_to_number(lhs, rhs));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result).deref().base.base,
    )
}

pub unsafe fn runtime_bigint_compare_to_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_compare_to_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::from_handle(args.at::<BigInt>(1));
    let rhs = DirectHandle::from_handle(args.at::<String>(2));
    let maybe_result = BigInt::compare_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    let result = comparison_result_to_bool(Operation::from_raw(mode as u8), Maybe::from_just(&raw const maybe_result));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result).deref().base.base,
    )
}

pub unsafe fn runtime_bigint_equal_to_bigint(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_bigint_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_bigint_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let lhs = DirectHandle::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::from_handle(args.at::<BigInt>(1));
    let result = BigInt::equal_to_bigint(lhs.deref(), rhs.deref());
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result).deref().base.base,
    )
}

pub unsafe fn runtime_bigint_equal_to_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let lhs = DirectHandle::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::from_handle(args.at::<Object>(1));
    let result = BigInt::equal_to_number(lhs, rhs);
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result).deref().base.base,
    )
}

pub unsafe fn runtime_bigint_equal_to_string(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_string_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_string_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let lhs = DirectHandle::from_handle(args.at::<BigInt>(0));
    let rhs = DirectHandle::from_handle(args.at::<String>(1));
    let maybe_result = BigInt::equal_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::from_just(&raw const maybe_result),
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_bigint_to_number(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_to_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let x = DirectHandle::from_handle(args.at::<BigInt>(0));
    BigInt::to_number(isolate, x).deref_2().base
}

pub unsafe fn runtime_to_bigint(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_bigint_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let x = DirectHandle::from_handle(args.at::<Object>(0));
    return_result_or_failure!(isolate, BigInt::from_object_direct_handle(isolate, x), BigInt);
}

pub unsafe fn runtime_to_bigint_convert_number(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_bigint_convert_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_convert_number_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut x = DirectHandle::from_handle(args.at::<Object>(0));
    if is_js_receiver(x.deref_object()) {
        assign_return_failure_on_exception!(
            isolate,
            &raw mut x,
            JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<JSReceiver, Object, _, _>(x),
                ToPrimitiveHint::Number
            )
        );
    }
    if is_number(x.deref_object()) {
        return_result_or_failure_2!(isolate, BigInt::from_number(isolate, x), BigInt);
    } else {
        return_result_or_failure!(isolate, BigInt::from_object_direct_handle(isolate, x), BigInt);
    }
}

pub unsafe fn runtime_bigint_exponentiate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_exponentiate_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_exponentiate_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let left_obj = DirectHandle::from_handle(args.at::<Object>(0));
    let right_obj = DirectHandle::from_handle(args.at::<Object>(1));
    if !is_bigint(left_obj.deref_object()) || !is_bigint(right_obj.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::BigIntMixedTypes));
    }
    let left = cast::<BigInt, Object, _, DirectHandle<BigInt>>(left_obj);
    let right = cast::<BigInt, Object, _, DirectHandle<BigInt>>(right_obj);
    return_result_or_failure!(isolate, BigInt::exponentiate(isolate, left, right), BigInt);
}

pub unsafe fn runtime_bigint_unary_op(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_unary_op_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_unary_op_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::from_handle(args.at::<BigInt>(0));
    let opcode = args.smi_value_at(1);
    let op = Operation::from_raw(opcode as u8);
    let result: MaybeDirectHandle<BigInt> = match op {
        Operation::BitwiseNot => BigInt::bitwise_not(isolate, x),
        Operation::Negate => MaybeDirectHandle::<BigInt>::from_handle(BigInt::unary_minus(isolate, x)),
        Operation::Increment => MaybeDirectHandle::from_maybe_handle(BigInt::increment(isolate, x)),
        Operation::Decrement => MaybeDirectHandle::from_maybe_handle(BigInt::decrement(isolate, x)),
        _ => unreachable!(),
    };
    return_result_or_failure!(isolate, result, BigInt);
}
