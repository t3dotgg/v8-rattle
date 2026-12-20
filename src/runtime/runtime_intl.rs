// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-intl.cc

use crate::include::v8_isolate::UseCounterFeature;
use crate::src::common::globals::AllocationType;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure, return_result_or_failure_2};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::{ConsString, String};
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

/// https://tc39.es/ecma402/#sec-formatlist
pub unsafe fn runtime_format_list(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlist
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_format_list_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_format_list_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let list_format = DirectHandle::from_handle(args.at::<JSListFormat>(0));
    let list = DirectHandle::from_handle(args.at::<FixedArray>(1));
    return_result_or_failure!(isolate, JSListFormat::format_list(isolate, list_format, list), String);
}

/// https://tc39.es/ecma402/#sec-formatlisttoparts
pub unsafe fn runtime_format_list_to_parts(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlisttoparts
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_format_list_to_parts_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_format_list_to_parts_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let list_format = DirectHandle::from_handle(args.at::<JSListFormat>(0));
    let list = DirectHandle::from_handle(args.at::<FixedArray>(1));
    return_result_or_failure!(isolate, JSListFormat::format_list_to_parts(isolate, list_format, list), JSArray);
}

pub unsafe fn runtime_string_to_lower_case_intl(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_lower_case_intl_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_lower_case_intl_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let mut s = args.at::<String>(0);
    s = String::flatten_isolate::<_, Handle<ConsString>>(isolate, s, AllocationType::Young);
    return_result_or_failure_2!(isolate, Intl::convert_to_lower(isolate, DirectHandle::from_handle(s)), String);
}

pub unsafe fn runtime_string_to_upper_case_intl(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_upper_case_intl_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_upper_case_intl_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 1);
    let mut s = args.at::<String>(0);
    s = String::flatten_isolate::<_, Handle<ConsString>>(isolate, s, AllocationType::Young);
    return_result_or_failure!(isolate, Intl::convert_to_upper(isolate, DirectHandle::from_handle(s)), String);
}

pub unsafe fn runtime_string_to_locale_lower_case(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_locale_lower_case_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_locale_lower_case_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(args.length(), 2);
    let s = DirectHandle::from_handle(args.at::<String>(0));
    let locale = DirectHandle::from_handle(args.at::<Object>(1));
    Isolate::count_usage(isolate, UseCounterFeature::StringToLocaleLowerCase);
    return_result_or_failure!(isolate, Intl::string_locale_convert_case(isolate, s, false, locale), String);
}
