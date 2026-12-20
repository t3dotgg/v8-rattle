// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-numbers.cc

use crate::src::common::globals::allocation_type;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_String_};
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::numbers::conversions::{ALLOW_TRAILING_JUNK, DoubleToInt32, StringToDouble_Isolate_ptr, StringToInt};
use crate::src::objects::object_predicates::{IsNumber, IsSmi_Tagged_Object};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_StringToNumber(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToNumber(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToNumber(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let subject = RuntimeArguments::at_String_(&raw const args, 0);
    String_::ToNumber_Handle(isolate, subject).op_deref().base
}

pub unsafe fn Runtime_StringParseInt(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringParseInt(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringParseInt(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = RuntimeArguments::at_Object(&raw const args, 0);
    let mut radix = RuntimeArguments::at_Object(&raw const args, 1);
    // Convert {string} to a String first, and flatten it.
    let mut subject = Handle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, string).To_String_(&raw mut subject) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    subject = String_::Flatten_String__Handle(isolate, subject, allocation_type::kYoung);
    // Convert {radix} to Int32.
    if !IsNumber(radix.op_deref()) {
        let isolate___2 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, radix).To_Object(&raw mut radix) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
            );
        }
    }
    let radix32 = DoubleToInt32(Object::NumberValue_Tagged_Object(radix.op_deref()));
    if radix32 != 0 && (radix32 < 2 || radix32 > 36) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let result = StringToInt(isolate, DirectHandle_String_::new_String_(subject), radix32);
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, result).op_deref().base
}

pub unsafe fn Runtime_StringParseFloat(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringParseFloat(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringParseFloat(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let value = StringToDouble_Isolate_ptr(isolate, subject, ALLOW_TRAILING_JUNK, f64::NAN);
    FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, value).op_deref().base
}

pub unsafe fn Runtime_NumberToStringSlow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_NumberToStringSlow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_NumberToStringSlow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::NumberToString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 0)),
            number_cache_mode::kSetOnly,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_Float64ToStringSlow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_Float64ToStringSlow(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_Float64ToStringSlow(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Don't try to canonicalize values. CSA::Float64ToString() machinery
    // does not check the SmiStringCache, so returning values from there
    // will not put an entry to DoubleStringCache.
    let canonicalize: bool = false;
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase_Factory::DoubleToString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            IsolateData::GetRawArgument_f64(Isolate::isolate_data(isolate), 0),
            canonicalize,
            number_cache_mode::kSetOnly,
        )
        .op_deref()
        .base
        .base,
    )
}

pub unsafe fn Runtime_MaxSmi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_MaxSmi(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_MaxSmi(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(Smi::kMaxValue).base)
}

pub unsafe fn Runtime_IsSmi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_IsSmi(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_IsSmi(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let obj = RuntimeArguments::op_index(&raw const args, 0);
    Tagged_Object::new_TaggedImpl_1_usize(
        ReadOnlyRoots::new_Isolate_ptr(isolate).boolean_value(IsSmi_Tagged_Object(obj)).base.base.base,
    )
}
