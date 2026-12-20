// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-generator.cc

use crate::src::base::logging::{check, check_implies, unreachable};
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::function_kind::{is_async_function, is_async_generator_function, is_resumable_function};
use crate::src::objects::heap_object::is_js_async_generator_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject, ResumeMode};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::union::JSAny;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_async_function_await(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_await_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_await_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_enter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_enter_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_enter_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_reject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_reject_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_reject_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_function_resolve(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_function_resolve_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_function_resolve_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_create_js_generator_object(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_create_js_generator_object_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_create_js_generator_object_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let function = DirectHandle::from_handle(args.at::<JSFunction>(0));
    let receiver = DirectHandle::from_handle(args.at::<JSAny>(1));
    check_implies!(
        is_async_function(SharedFunctionInfo::kind(JSFunction::shared(function.arrow().arrow().arrow()).arrow())),
        is_async_generator_function(SharedFunctionInfo::kind(
            JSFunction::shared(function.arrow().arrow().arrow()).arrow()
        )),
        c"IsAsyncFunction(function->shared()->kind()) implies IsAsyncGeneratorFunction(function->shared()->kind())"
    );
    check!(
        is_resumable_function(SharedFunctionInfo::kind(JSFunction::shared(function.arrow().arrow().arrow()).arrow())),
        c"IsResumableFunction(function->shared()->kind())"
    );
    // Underlying function needs to have bytecode available.
    // DCHECK(function->shared()->has_bytecode_array());
    // TODO(40931165): load bytecode array from function's dispatch table entry
    // when available instead of shared function info.
    let bytecode = SharedFunctionInfo::get_bytecode_array_isolate(
        JSFunction::shared(function.arrow().arrow().arrow()).arrow(),
        isolate,
    );
    let length = (BytecodeArray::parameter_count_without_receiver(bytecode.arrow()) as i32)
        .wrapping_add(BytecodeArray::register_count(bytecode.arrow()));
    let parameters_and_registers = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        length as u32,
        AllocationType::Young,
        AllocationHint::new(),
    ));
    let generator = Factory::new_js_generator_object(Isolate::factory(isolate), function);
    let raw_generator = generator.deref();
    JSGeneratorObject::set_function(raw_generator.arrow(), function.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    JSGeneratorObject::set_context(
        raw_generator.arrow(),
        Isolate::context(isolate),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSGeneratorObject::set_receiver(raw_generator.arrow(), receiver.deref_2(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    JSGeneratorObject::set_parameters_and_registers(
        raw_generator.arrow(),
        parameters_and_registers.deref(),
        WriteBarrierMode::UPDATE_WRITE_BARRIER,
    );
    JSGeneratorObject::set_resume_mode(raw_generator.arrow(), ResumeMode::Next as i32);
    JSGeneratorObject::set_continuation(raw_generator.arrow(), JSGeneratorObject::GENERATOR_EXECUTING);
    if is_js_async_generator_object(raw_generator.base) {
        JSAsyncGeneratorObject::set_is_awaiting(
            cast::<JSAsyncGeneratorObject, JSGeneratorObject, _, Tagged<JSAsyncGeneratorObject>>(raw_generator).arrow(),
            0,
        );
    }
    TaggedObject::from_tagged_impl(raw_generator.base.base)
}

pub unsafe fn runtime_generator_close(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_close_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_close_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_get_function(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_get_function_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_get_function_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let generator = DirectHandle::from_handle(args.at::<JSGeneratorObject>(0));
    TaggedObject::from_tagged_impl(JSGeneratorObject::function(generator.arrow().arrow().arrow()).base.base)
}

pub unsafe fn runtime_async_generator_await(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_await_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_await_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_resolve(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_resolve_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_resolve_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_reject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_reject_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_reject_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_async_generator_yield_with_await(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_async_generator_yield_with_await_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_async_generator_yield_with_await_impl(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_get_resume_mode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_get_resume_mode_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_get_resume_mode_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}

pub unsafe fn runtime_generator_yield_result(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_generator_yield_result_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_generator_yield_result_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    unreachable!()
}
