// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-bigint.cc

use crate::src::base::logging::unreachable;
use crate::src::common::globals::ToPrimitiveHint;
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::operation::Operation;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception_5, maybe_return, return_result_or_failure, return_result_or_failure_6,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_bigint, is_js_receiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, comparison_result_to_bool};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_bigint_compare_to_number(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_compare_to_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(3, args.length());
    let mode = args.smi_value_at(0);
    let lhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(1));
    let rhs = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(2));
    let result = comparison_result_to_bool(Operation::from_raw(mode as u8), BigInt::compare_to_number(lhs, rhs));
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result).deref().base.base)
}

pub unsafe fn runtime_bigint_compare_to_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_compare_to_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_compare_to_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(3, args.length());
    let mode = args.smi_value_at(0);
    let lhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(1));
    let rhs = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(2));
    let maybe_result = BigInt::compare_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    let result = comparison_result_to_bool(Operation::from_raw(mode as u8), maybe_result.from_just());
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result).deref().base.base)
}

pub unsafe fn runtime_bigint_equal_to_bigint(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_bigint_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_bigint_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let lhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(0));
    let rhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(1));
    let result = BigInt::equal_to_bigint(lhs.deref(), rhs.deref());
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result).deref().base.base)
}

pub unsafe fn runtime_bigint_equal_to_number(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let lhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(0));
    let rhs = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = BigInt::equal_to_number(lhs, rhs);
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(result).deref().base.base)
}

pub unsafe fn runtime_bigint_equal_to_string(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_equal_to_string_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_equal_to_string_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let lhs = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(0));
    let rhs = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(1));
    let maybe_result = BigInt::equal_to_string(isolate, lhs, rhs);
    maybe_return!(
        maybe_result,
        TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base)
    );
    TaggedObject::from_tagged_impl(isolate.factory().to_boolean(maybe_result.from_just()).deref().base.base)
}

pub unsafe fn runtime_bigint_to_number(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_to_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_to_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let x = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(0));
    BigInt::to_number(isolate, x).deref().base
}

pub unsafe fn runtime_to_bigint(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_bigint_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    return_result_or_failure_6!(isolate, BigInt::from_object_direct_handle(isolate, x));
}

pub unsafe fn runtime_to_bigint_convert_number(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_to_bigint_convert_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_to_bigint_convert_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let mut x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    if is_js_receiver(x.deref_object()) {
        assign_return_failure_on_exception_5!(
            isolate,
            x.p(),
            JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<JSReceiver, Object, _, _>(x),
                ToPrimitiveHint::Number
            )
        );
    }
    if is_number(x.deref_object()) {
        return_result_or_failure!(isolate, BigInt::from_number(isolate, x), BigInt);
    } else {
        return_result_or_failure_6!(isolate, BigInt::from_object_direct_handle(isolate, x));
    }
}

pub unsafe fn runtime_bigint_exponentiate(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_exponentiate_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_exponentiate_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let left_obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let right_obj = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    if !is_bigint(left_obj.deref_object()) || !is_bigint(right_obj.deref_object()) {
        throw_new_error_return_failure!(isolate, new_type_error(MessageTemplate::BigIntMixedTypes));
    }
    let left = cast::<BigInt, Object, _, DirectHandle<BigInt>>(left_obj);
    let right = cast::<BigInt, Object, _, DirectHandle<BigInt>>(right_obj);
    return_result_or_failure_6!(isolate, BigInt::exponentiate(isolate, left, right));
}

pub unsafe fn runtime_bigint_unary_op(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_bigint_unary_op_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_bigint_unary_op_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = <DirectHandle<BigInt>>::from_handle(args.at::<BigInt, Handle_2<BigInt>>(0));
    let opcode = args.smi_value_at(1);
    let op = Operation::from_raw(opcode as u8);
    let result: MaybeDirectHandle<BigInt> = match op {
        Operation::BitwiseNot => BigInt::bitwise_not(isolate, x),
        Operation::Negate => MaybeDirectHandle::<BigInt>::from_handle::<BigInt, _>(BigInt::unary_minus(isolate, x)),
        Operation::Increment => MaybeDirectHandle::from_maybe_handle(BigInt::increment(isolate, x)),
        Operation::Decrement => MaybeDirectHandle::from_maybe_handle(BigInt::decrement(isolate, x)),
        _ => unreachable!(),
    };
    return_result_or_failure_6!(isolate, result);
}
