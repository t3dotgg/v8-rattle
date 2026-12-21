// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-generator.cc

use crate::src::base::logging::{check, check_implies, unreachable};
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::{is_async_function, is_async_generator_function, is_resumable_function};
use crate::src::objects::heap_object::is_js_async_generator_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_async_function_await(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_await_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_await_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_enter(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_enter_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_enter_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_reject(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_reject_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_reject_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_resolve(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_resolve_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_resolve_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_create_js_generator_object(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_js_generator_object_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_js_generator_object_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let function = <DirectHandle<JSFunction>>::from_handle(args.at::<JSFunction, Handle_2<JSFunction>>(0));
    let receiver = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(args.at::<JSAny, Handle<JSAny>>(1));
    check_implies!(
        is_async_function(function.shared().kind()),
        is_async_generator_function(function.shared().kind()),
        c"IsAsyncFunction(function->shared()->kind()) implies IsAsyncGeneratorFunction(function->shared()->kind())"
    );
    check!(is_resumable_function(function.shared().kind()), c"IsResumableFunction(function->shared()->kind())");
    // Underlying function needs to have bytecode available.
    // DCHECK(function->shared()->has_bytecode_array());
    // TODO(40931165): load bytecode array from function's dispatch table entry
    // when available instead of shared function info.
    let bytecode = function.shared().get_bytecode_array_isolate(isolate);
    let length = (bytecode.parameter_count_without_receiver() as i32).wrapping_add(bytecode.register_count());
    let parameters_and_registers = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
        length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let generator = isolate.factory().new_js_generator_object(function);
    let raw_generator = generator.deref();
    raw_generator.set_function(function.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_generator.set_context(isolate.context(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_generator.set_receiver(receiver.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_generator
        .set_parameters_and_registers(parameters_and_registers.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    raw_generator.set_resume_mode(ResumeMode::Next as i32);
    raw_generator.set_continuation(JSGeneratorObject::GENERATOR_EXECUTING);
    if is_js_async_generator_object(raw_generator.base) {
        cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Tagged<JSAsyncGeneratorObject>>(raw_generator)
            .set_is_awaiting(0);
    }
    TaggedObject::from_tagged_impl(raw_generator.base.base)
}

pub unsafe fn runtime_generator_close(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_close_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_close_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_get_function(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_get_function_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_get_function_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let generator =
        <DirectHandle<JSGeneratorObject>>::from_handle(args.at::<JSGeneratorObject, Handle_2<JSGeneratorObject>>(0));
    TaggedObject::from_tagged_impl(generator.function().base.base)
}

pub unsafe fn runtime_async_generator_await(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_await_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_await_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_resolve(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_resolve_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_resolve_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_reject(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_reject_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_reject_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_yield_with_await(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_yield_with_await_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_yield_with_await_impl(
    args: RuntimeArguments,
    isolate: Ptr<Isolate>,
) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_get_resume_mode(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_get_resume_mode_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_get_resume_mode_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_yield_result(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_yield_result_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_yield_result_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}
