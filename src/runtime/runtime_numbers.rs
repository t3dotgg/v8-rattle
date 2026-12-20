// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-numbers.cc

use crate::src::common::globals::{AllocationType, ArgumentsType};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::numbers::conversions::{ConversionFlag, double_to_int32, string_to_double_isolate, string_to_int};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_string_to_number(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_number_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_number_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let subject = args.at::<String>(0);
    String::to_number_handle(isolate, subject).deref_3().base
}

/// ES6 18.2.5 parseInt(string, radix) slow path
pub unsafe fn runtime_string_parse_int(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 18.2.5 parseInt(string, radix) slow path
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_parse_int_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_parse_int_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let string = args.at::<Object>(0);
    let mut radix = args.at::<Object>(1);
    // Convert {string} to a String first, and flatten it.
    let mut subject = Handle::<String>::new();
    if !Object::to_string_object_handle(isolate, string).to(&raw mut subject) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    subject = String::flatten_isolate_string_handle(isolate, subject, AllocationType::Young);
    // Convert {radix} to Int32.
    if !is_number(radix.deref_object()) {
        if !Object::to_number_object_handle(isolate, radix).to_object(&raw mut radix) {
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
    }
    let radix32 = double_to_int32(Object::number_value_object(radix.deref_object()));
    if radix32 != 0 && (radix32 < 2 || radix32 > 36) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let result = string_to_int(isolate, DirectHandle::<String>::from_handle(subject), radix32);
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, result)
        .deref_3()
        .base
}

/// ES6 18.2.4 parseFloat(string)
pub unsafe fn runtime_string_parse_float(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // ES6 18.2.4 parseFloat(string)
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_parse_float_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_parse_float_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let subject = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let value = string_to_double_isolate(isolate, subject, ConversionFlag::ALLOW_TRAILING_JUNK, f64::NAN);
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .deref_3()
        .base
}

pub unsafe fn runtime_number_to_string_slow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_number_to_string_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_number_to_string_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::number_to_string_with_number(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::<Object>::from_handle(args.at::<Object>(0)),
            NumberCacheMode::SetOnly,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_float64_to_string_slow(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_float64_to_string_slow_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_float64_to_string_slow_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Don't try to canonicalize values. CSA::Float64ToString() machinery
    // does not check the SmiStringCache, so returning values from there
    // will not put an entry to DoubleStringCache.
    let canonicalize = false;
    TaggedObject::from_tagged_impl(
        FactoryBase::<Factory>::double_to_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            IsolateData::get_raw_argument::<f64>(Isolate::isolate_data_mut(isolate), 0),
            canonicalize,
            NumberCacheMode::SetOnly,
        )
        .deref()
        .base
        .base,
    )
}

pub unsafe fn runtime_max_smi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_max_smi_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_max_smi_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    TaggedObject::from_tagged_impl(Smi::from_int(Smi::MAX_VALUE).base)
}

pub unsafe fn runtime_is_smi(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_is_smi_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_smi_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(is_smi_object(obj)).base.base.base,
    )
}
