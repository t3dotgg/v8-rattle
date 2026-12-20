// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-bigint.cc

use crate::include::v8_maybe::{Maybe_ComparisonResult, Maybe_bool};
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::to_primitive_hint;
use crate::src::common::message_template::message_template;
use crate::src::common::operation::{Operation, operation};
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_BigInt,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_BigInt;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{Cast_BigInt_Object_DirectHandle, Cast_JSReceiver_Object_DirectHandle};
use crate::src::objects::heap_object::{IsBigInt, IsJSReceiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::ComparisonResultToBool;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_BigIntCompareToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntCompareToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntCompareToNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let mode = RuntimeArguments::smi_value_at(&raw const args, 0);
    let lhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 1));
    let rhs = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 2));
    let result = ComparisonResultToBool(mode as Operation, BigInt::CompareToNumber(lhs, rhs));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(Isolate::factory(isolate) as *mut FactoryBase_Factory, result)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_BigIntCompareToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntCompareToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntCompareToString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mode = RuntimeArguments::smi_value_at(&raw const args, 0);
    let lhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 1));
    let rhs = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 2));
    let maybe_result = BigInt::CompareToString(isolate, lhs, rhs);
    if maybe_result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let result = ComparisonResultToBool(mode as Operation, Maybe_ComparisonResult::FromJust(&raw const maybe_result));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(Isolate::factory(isolate) as *mut FactoryBase_Factory, result)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToBigInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToBigInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToBigInt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let lhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 0));
    let rhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 1));
    let result = BigInt::EqualToBigInt(lhs.op_deref(), rhs.op_deref());
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(Isolate::factory(isolate) as *mut FactoryBase_Factory, result)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let lhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 0));
    let rhs = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    let result = BigInt::EqualToNumber(lhs, rhs);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(Isolate::factory(isolate) as *mut FactoryBase_Factory, result)
            .op_deref()
            .base
            .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToString(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 0));
    let rhs = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 1));
    let maybe_result = BigInt::EqualToString(isolate, lhs, rhs);
    if maybe_result.IsEmpty() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::ToBoolean(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            Maybe_bool::FromJust_const(&raw const maybe_result),
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntToNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 0));
    BigInt::ToNumber(isolate, x).op_deref().base
}

pub unsafe fn Runtime_ToBigInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToBigInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToBigInt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let mut result__ = DirectHandle_BigInt::new();
    let isolate__ = isolate;
    if !BigInt::FromObject_DirectHandle(isolate, x).To_BigInt(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_ToBigIntConvertNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_ToBigIntConvertNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToBigIntConvertNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut x = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    if IsJSReceiver(x.op_deref()) {
        let isolate__ = isolate;
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            Cast_JSReceiver_Object_DirectHandle(x, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kNumber,
        )
        .To_Object(&raw mut x)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    if IsNumber(x.op_deref()) {
        let mut result__ = Handle_BigInt::new();
        let isolate___2 = isolate;
        if !BigInt::FromNumber(isolate, x).To_BigInt(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
    } else {
        let mut result___2 = DirectHandle_BigInt::new();
        let isolate___3 = isolate;
        if !BigInt::FromObject_DirectHandle(isolate, x).To_BigInt(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
    }
}

pub unsafe fn Runtime_BigIntExponentiate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntExponentiate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntExponentiate(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left_obj = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0));
    let right_obj = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    if !IsBigInt(left_obj.op_deref()) || !IsBigInt(right_obj.op_deref()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kBigIntMixedTypes)
                    .op_deref()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let left = Cast_BigInt_Object_DirectHandle(left_obj, SourceLocation::CurrentIfDebug());
    let right = Cast_BigInt_Object_DirectHandle(right_obj, SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_BigInt::new();
    let isolate___2 = isolate;
    if !BigInt::Exponentiate(isolate, left, right).To_BigInt(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_BigIntUnaryOp(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_BigIntUnaryOp(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntUnaryOp(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle_BigInt::new_BigInt(RuntimeArguments::at_BigInt(&raw const args, 0));
    let opcode = RuntimeArguments::smi_value_at(&raw const args, 1);
    let op = opcode as Operation;
    let mut result = MaybeDirectHandle_BigInt::new();
    match op {
        operation::kBitwiseNot => {
            result = BigInt::BitwiseNot(isolate, x);
        }
        operation::kNegate => {
            result = MaybeDirectHandle_BigInt::new_BigInt(BigInt::UnaryMinus(isolate, x));
        }
        operation::kIncrement => {
            result = MaybeDirectHandle_BigInt::new_BigInt_MaybeHandle_BigInt(BigInt::Increment(isolate, x));
        }
        operation::kDecrement => {
            result = MaybeDirectHandle_BigInt::new_BigInt_MaybeHandle_BigInt(BigInt::Decrement(isolate, x));
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    let mut result__ = DirectHandle_BigInt::new();
    let isolate__ = isolate;
    if !result.To_BigInt(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}
