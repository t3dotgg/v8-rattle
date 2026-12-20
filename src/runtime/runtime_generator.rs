// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-generator.cc

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d1ea1;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::function_kind::{IsAsyncFunction, IsAsyncGeneratorFunction, IsResumableFunction};
use crate::src::objects::heap_object::IsJSAsyncGeneratorObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::{JSAsyncGeneratorObject, JSGeneratorObject};
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;

pub unsafe fn Runtime_AsyncFunctionAwait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncFunctionAwait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncFunctionAwait(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncFunctionEnter(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncFunctionEnter(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncFunctionEnter(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncFunctionReject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncFunctionReject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncFunctionReject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncFunctionResolve(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncFunctionResolve(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncFunctionResolve(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_CreateJSGeneratorObject(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_CreateJSGeneratorObject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_CreateJSGeneratorObject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let function = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.at::<JSFunction>(0));
    let receiver = DirectHandle::<JSAny>::internal_new_T_674_f08ef(args.at::<JSAny>(1));
    rt::check!(
        !IsAsyncFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
        )) || IsAsyncGeneratorFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
        )),
        V8_Fatal,
        c"IsAsyncFunction(function->shared()->kind()) implies IsAsyncGeneratorFunction(function->shared()->kind())"
    );
    rt::check!(
        IsResumableFunction(SharedFunctionInfo::kind(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
        )),
        V8_Fatal,
        c"IsResumableFunction(function->shared()->kind())"
    );
    // Underlying function needs to have bytecode available.
    // TODO(40931165): load bytecode array from function's dispatch table entry
    // when available instead of shared function info.
    let bytecode = SharedFunctionInfo::GetBytecodeArray_Isolate(
        JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        isolate,
    );
    let length = (BytecodeArray::parameter_count_without_receiver(bytecode.op_arrow()) as i32)
        .wrapping_add(BytecodeArray::register_count(bytecode.op_arrow()));
    let parameters_and_registers = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        ),
    );
    let generator = Factory::NewJSGeneratorObject(Isolate::factory(isolate), function);
    let raw_generator = generator.internal_op_deref_const_6bcd5();
    JSGeneratorObject::set_function(
        raw_generator.op_arrow(),
        function.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    JSGeneratorObject::set_context(raw_generator.op_arrow(), Isolate::context(isolate), UPDATE_WRITE_BARRIER);
    JSGeneratorObject::set_receiver(
        raw_generator.op_arrow(),
        receiver.internal_op_deref_const_8c205(),
        UPDATE_WRITE_BARRIER,
    );
    JSGeneratorObject::set_parameters_and_registers(
        raw_generator.op_arrow(),
        parameters_and_registers.internal_op_deref_const_6bcd5(),
        UPDATE_WRITE_BARRIER,
    );
    JSGeneratorObject::set_resume_mode(raw_generator.op_arrow(), JSGeneratorObject::kNext as i32);
    JSGeneratorObject::set_continuation(raw_generator.op_arrow(), JSGeneratorObject::kGeneratorExecuting);
    if IsJSAsyncGeneratorObject(raw_generator.base) {
        JSAsyncGeneratorObject::set_is_awaiting(
            internal_Cast_T_SourceLocation_520_d1ea1::<JSGeneratorObject, JSAsyncGeneratorObject>(
                raw_generator,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            0,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(raw_generator.base.base)
}

pub unsafe fn Runtime_GeneratorClose(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GeneratorClose(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GeneratorClose(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_GeneratorGetFunction(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GeneratorGetFunction(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GeneratorGetFunction(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let generator = DirectHandle::<JSGeneratorObject>::internal_new_T_674_f08ef(args.at::<JSGeneratorObject>(0));
    Tagged_Object::new_TaggedImpl_1_usize(
        JSGeneratorObject::function(generator.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base.base,
    )
}

pub unsafe fn Runtime_AsyncGeneratorAwait(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncGeneratorAwait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncGeneratorAwait(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncGeneratorResolve(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncGeneratorResolve(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncGeneratorResolve(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncGeneratorReject(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncGeneratorReject(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncGeneratorReject(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AsyncGeneratorYieldWithAwait(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_AsyncGeneratorYieldWithAwait(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AsyncGeneratorYieldWithAwait(
    args: Arguments<0>,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_GeneratorGetResumeMode(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GeneratorGetResumeMode(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GeneratorGetResumeMode(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_GeneratorYieldResult(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_GeneratorYieldResult(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_GeneratorYieldResult(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    // Runtime call is implemented in InterpreterIntrinsics and lowered in
    // JSIntrinsicLowering
    rt::fatal!(V8_Fatal, c"unreachable code")
}
