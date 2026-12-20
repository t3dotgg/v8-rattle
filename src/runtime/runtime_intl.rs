// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-intl.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::common::globals::{AllocationType, ArgumentsType};
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure_2, return_result_or_failure_4};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/ecma402/#sec-formatlist
pub unsafe fn runtime_format_list(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlist
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_format_list_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_format_list_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format = DirectHandle::<JSListFormat>::from_handle(args.at::<JSListFormat>(0));
    let list = DirectHandle::<FixedArray>::from_handle(args.at::<FixedArray>(1));
    return_result_or_failure_2!(JSListFormat::format_list(isolate, list_format, list), isolate);
}

/// https://tc39.es/ecma402/#sec-formatlisttoparts
pub unsafe fn runtime_format_list_to_parts(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlisttoparts
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_format_list_to_parts_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_format_list_to_parts_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format = DirectHandle::<JSListFormat>::from_handle(args.at::<JSListFormat>(0));
    let list = DirectHandle::<FixedArray>::from_handle(args.at::<FixedArray>(1));
    return_result_or_failure_4!(JSListFormat::format_list_to_parts(isolate, list_format, list), isolate);
}

pub unsafe fn runtime_string_to_lower_case_intl(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_lower_case_intl_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_lower_case_intl_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = args.at::<String>(0);
    s = String::flatten_isolate_string_handle(isolate, s, AllocationType::Young);
    let mut result = Handle::<String>::new();
    if !Intl::convert_to_lower(isolate, DirectHandle::<String>::from_handle(s)).to(&raw mut result) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

pub unsafe fn runtime_string_to_upper_case_intl(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_upper_case_intl_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_upper_case_intl_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = args.at::<String>(0);
    s = String::flatten_isolate_string_handle(isolate, s, AllocationType::Young);
    return_result_or_failure_2!(Intl::convert_to_upper(isolate, DirectHandle::<String>::from_handle(s)), isolate);
}

pub unsafe fn runtime_string_to_locale_lower_case(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_string_to_locale_lower_case_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_locale_lower_case_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let s = DirectHandle::<String>::from_handle(args.at::<String>(0));
    let locale = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    Isolate::count_usage(isolate, UseCounterFeature::StringToLocaleLowerCase);
    return_result_or_failure_2!(Intl::string_locale_convert_case(isolate, s, false, locale), isolate);
}
