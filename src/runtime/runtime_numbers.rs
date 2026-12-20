// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-numbers.cc

use crate::src::common::globals::allocation_type;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, number_cache_mode};
use crate::src::numbers::conversions::{ALLOW_TRAILING_JUNK, DoubleToInt32, StringToDouble_Isolate_ptr, StringToInt};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_StringToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToNumber(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let subject = args.at::<String_>(0);
    String_::ToNumber_Handle(isolate, subject).internal_op_deref_const_fd519().base
}

/// ES6 18.2.5 parseInt(string, radix) slow path
pub unsafe fn Runtime_StringParseInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 18.2.5 parseInt(string, radix) slow path
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringParseInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringParseInt(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = args.at::<Object>(0);
    let mut radix = args.at::<Object>(1);
    // Convert {string} to a String first, and flatten it.
    let mut subject = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, string).internal_To_T_const_80_722a3(&raw mut subject) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    subject = String_::Flatten_String__Handle(isolate, subject, allocation_type::kYoung);
    // Convert {radix} to Int32.
    if !IsNumber(radix.internal_op_deref_const_2e33d()) {
        let isolate_3 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, radix).internal_To_T_const_80_6436d::<Object>(&raw mut radix) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
            );
        }
    }
    let radix32 = DoubleToInt32(Object::NumberValue_Tagged_Object(radix.internal_op_deref_const_2e33d()));
    if radix32 != 0 && (radix32 < 2 || radix32 > 36) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let result = StringToInt(isolate, DirectHandle::<String_>::internal_new_T_674_f08ef(subject), radix32);
    FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
        .internal_op_deref_const_fd519()
        .base
}

/// ES6 18.2.4 parseFloat(string)
pub unsafe fn Runtime_StringParseFloat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 18.2.4 parseFloat(string)
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringParseFloat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringParseFloat(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let value = StringToDouble_Isolate_ptr(isolate, subject, ALLOW_TRAILING_JUNK, f64::NAN);
    FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_fd519()
        .base
}

pub unsafe fn Runtime_NumberToStringSlow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_NumberToStringSlow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NumberToStringSlow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NumberToString_DirectHandle_Object_NumberCacheMode_13b06(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(0)),
            number_cache_mode::kSetOnly,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_Float64ToStringSlow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_Float64ToStringSlow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Float64ToStringSlow(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Don't try to canonicalize values. CSA::Float64ToString() machinery
    // does not check the SmiStringCache, so returning values from there
    // will not put an entry to DoubleStringCache.
    let canonicalize = false;
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_DoubleToString_f64_bool_NumberCacheMode_758b2(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            IsolateData::GetRawArgument::<f64>(Isolate::isolate_data(isolate), 0),
            canonicalize,
            number_cache_mode::kSetOnly,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

pub unsafe fn Runtime_MaxSmi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_MaxSmi(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MaxSmi(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Smi::kMaxValue).base)
}

pub unsafe fn Runtime_IsSmi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_IsSmi(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsSmi(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let obj = args.op_index(0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsSmi_Tagged_Object(obj)).base.base.base,
    )
}
