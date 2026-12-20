// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-bigint.cc

use crate::include::v8_maybe::Maybe;
use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::to_primitive_hint;
use crate::src::common::message_template::message_template;
use crate::src::common::operation::{Operation, operation};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::heap_object::{IsBigInt, IsJSReceiver};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{ComparisonResultToBool, Object};
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_BigIntCompareToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntCompareToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntCompareToNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(1));
    let rhs = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
    let result = ComparisonResultToBool(mode as Operation, BigInt::CompareToNumber(lhs, rhs));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntCompareToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntCompareToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntCompareToString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mode = args.smi_value_at(0);
    let lhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(1));
    let rhs = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(2));
    let maybe_result = BigInt::CompareToString(isolate, lhs, rhs);
    if maybe_result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    let result =
        ComparisonResultToBool(mode as Operation, Maybe::<i32>::v8_FromJust_const_fc48b(&raw const maybe_result));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToBigInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToBigInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToBigInt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let lhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(0));
    let rhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(1));
    let result = BigInt::EqualToBigInt(lhs.internal_op_deref_const_6bcd5(), rhs.internal_op_deref_const_6bcd5());
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let lhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(0));
    let rhs = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    let result = BigInt::EqualToNumber(lhs, rhs);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntEqualToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntEqualToString(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntEqualToString(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(0));
    let rhs = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(1));
    let maybe_result = BigInt::EqualToString(isolate, lhs, rhs);
    if maybe_result.v8_IsEmpty_const_ccf13() {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Maybe::<bool>::v8_FromJust_const_fc48b(&raw const maybe_result),
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_BigIntToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntToNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(0));
    BigInt::ToNumber(isolate, x).internal_op_deref_const_8c205().base
}

pub unsafe fn Runtime_ToBigInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToBigInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToBigInt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let mut result__ = DirectHandle::<BigInt>::new();
    let isolate__ = isolate;
    if !BigInt::FromObject_DirectHandle(isolate, x).internal_To_T_const_289_0bbc7(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_ToBigIntConvertNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_ToBigIntConvertNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_ToBigIntConvertNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut x = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    if IsJSReceiver(x.internal_op_deref_const_1a7e3()) {
        let isolate__ = isolate;
        if !JSReceiver::ToPrimitive_DirectHandle(
            isolate,
            internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(x, SourceLocation::CurrentIfDebug()),
            to_primitive_hint::kNumber,
        )
        .internal_To_T_const_289_0bbc7(&raw mut x)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
    }
    if IsNumber(x.internal_op_deref_const_1a7e3()) {
        let mut result__ = Handle::<BigInt>::new();
        let isolate___2 = isolate;
        if !BigInt::FromNumber(isolate, x).internal_To_T_const_80_722a3(&raw mut result__) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_a21ff().base.base)
    } else {
        let mut result___2 = DirectHandle::<BigInt>::new();
        let isolate___3 = isolate;
        if !BigInt::FromObject_DirectHandle(isolate, x).internal_To_T_const_289_0bbc7(&raw mut result___2) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        Tagged_Object::new_TaggedImpl_1_usize(result___2.internal_op_deref_const_6bcd5().base.base)
    }
}

pub unsafe fn Runtime_BigIntExponentiate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntExponentiate(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntExponentiate(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let left_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0));
    let right_obj = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    if !IsBigInt(left_obj.internal_op_deref_const_1a7e3()) || !IsBigInt(right_obj.internal_op_deref_const_1a7e3()) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError(Isolate::factory(isolate__), message_template::kBigIntMixedTypes)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let left = internal_Cast_T_SourceLocation_520_cef79::<Object, BigInt>(left_obj, SourceLocation::CurrentIfDebug());
    let right = internal_Cast_T_SourceLocation_520_cef79::<Object, BigInt>(right_obj, SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle::<BigInt>::new();
    let isolate___2 = isolate;
    if !BigInt::Exponentiate(isolate, left, right).internal_To_T_const_289_0bbc7(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_BigIntUnaryOp(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_BigIntUnaryOp(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_BigIntUnaryOp(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<BigInt>::internal_new_T_674_f08ef(args.at::<BigInt>(0));
    let opcode = args.smi_value_at(1);
    let op = opcode as Operation;
    let result: MaybeDirectHandle<BigInt> = match op {
        operation::kBitwiseNot => BigInt::BitwiseNot(isolate, x),
        operation::kNegate => MaybeDirectHandle::<BigInt>::new_T_263::<BigInt>(BigInt::UnaryMinus(isolate, x)),
        operation::kIncrement => MaybeDirectHandle::<BigInt>::internal_new_T_271_1b3f5(BigInt::Increment(isolate, x)),
        operation::kDecrement => MaybeDirectHandle::<BigInt>::internal_new_T_271_1b3f5(BigInt::Decrement(isolate, x)),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    };
    let mut result__ = DirectHandle::<BigInt>::new();
    let isolate__ = isolate;
    if !result.internal_To_T_const_289_0bbc7(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.internal_op_deref_const_6bcd5().base.base)
}
