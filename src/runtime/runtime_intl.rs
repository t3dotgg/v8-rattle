// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-intl.cc

use crate::src::common::globals::allocation_type;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

/// https://tc39.es/ecma402/#sec-formatlist
pub unsafe fn Runtime_FormatList(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlist
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FormatList(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FormatList(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format = DirectHandle::<JSListFormat>::internal_new_T_674_f08ef(args.at::<JSListFormat>(0));
    let list = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(args.at::<FixedArray>(1));
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !JSListFormat::FormatList(isolate, list_format, list).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

/// https://tc39.es/ecma402/#sec-formatlisttoparts
pub unsafe fn Runtime_FormatListToParts(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    // https://tc39.es/ecma402/#sec-formatlisttoparts
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_FormatListToParts(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FormatListToParts(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format = DirectHandle::<JSListFormat>::internal_new_T_674_f08ef(args.at::<JSListFormat>(0));
    let list = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(args.at::<FixedArray>(1));
    let mut result = DirectHandle::<JSArray>::new();
    let isolate_2 = isolate;
    if !JSListFormat::FormatListToParts(isolate, list_format, list).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_StringToLowerCaseIntl(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToLowerCaseIntl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToLowerCaseIntl(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = args.at::<String_>(0);
    s = String_::Flatten_String__Handle(isolate, s, allocation_type::kYoung);
    let mut result = Handle::<String_>::new();
    let isolate_2 = isolate;
    if !Intl::ConvertToLower(isolate, DirectHandle::<String_>::internal_new_T_674_f08ef(s))
        .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

pub unsafe fn Runtime_StringToUpperCaseIntl(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToUpperCaseIntl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToUpperCaseIntl(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = args.at::<String_>(0);
    s = String_::Flatten_String__Handle(isolate, s, allocation_type::kYoung);
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Intl::ConvertToUpper(isolate, DirectHandle::<String_>::internal_new_T_674_f08ef(s))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

pub unsafe fn Runtime_StringToLocaleLowerCase(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<0>::new(args_length, args_object);
    __RT_impl_Runtime_StringToLocaleLowerCase(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToLocaleLowerCase(args: Arguments<0>, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let s = DirectHandle::<String_>::internal_new_T_674_f08ef(args.at::<String_>(0));
    let locale = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringToLocaleLowerCase);
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Intl::StringLocaleConvertCase(isolate, s, false, locale).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}
