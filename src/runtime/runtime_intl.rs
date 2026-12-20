// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-intl.cc

use crate::src::common::globals::allocation_type;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_JSArray, DirectHandle_JSListFormat, DirectHandle_Object,
    DirectHandle_String_, HandleScope, Handle_String_,
};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_list_format::JSListFormat;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn Runtime_FormatList(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FormatList(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FormatList(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format =
        DirectHandle_JSListFormat::new_JSListFormat(RuntimeArguments::at_JSListFormat(&raw const args, 0));
    let list = DirectHandle_FixedArray::new_FixedArray(RuntimeArguments::at_FixedArray(&raw const args, 1));
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !JSListFormat::FormatList(isolate, list_format, list).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_FormatListToParts(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_FormatListToParts(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_FormatListToParts(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let list_format =
        DirectHandle_JSListFormat::new_JSListFormat(RuntimeArguments::at_JSListFormat(&raw const args, 0));
    let list = DirectHandle_FixedArray::new_FixedArray(RuntimeArguments::at_FixedArray(&raw const args, 1));
    let mut result__ = DirectHandle_JSArray::new();
    let isolate__ = isolate;
    if !JSListFormat::FormatListToParts(isolate, list_format, list).To_JSArray(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_StringToLowerCaseIntl(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToLowerCaseIntl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToLowerCaseIntl(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = RuntimeArguments::at_String_(&raw const args, 0);
    s = String_::Flatten_String__Handle(isolate, s, allocation_type::kYoung);
    let mut result__ = Handle_String_::new();
    let isolate__ = isolate;
    if !Intl::ConvertToLower(isolate, DirectHandle_String_::new_String_(s)).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_StringToUpperCaseIntl(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToUpperCaseIntl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToUpperCaseIntl(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut s = RuntimeArguments::at_String_(&raw const args, 0);
    s = String_::Flatten_String__Handle(isolate, s, allocation_type::kYoung);
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Intl::ConvertToUpper(isolate, DirectHandle_String_::new_String_(s)).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

pub unsafe fn Runtime_StringToLocaleLowerCase(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_StringToLocaleLowerCase(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_StringToLocaleLowerCase(
    args: RuntimeArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let s = DirectHandle_String_::new_String_(RuntimeArguments::at_String_(&raw const args, 0));
    let locale = DirectHandle_Object::new_Object(RuntimeArguments::at_Object(&raw const args, 1));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kStringToLocaleLowerCase);
    let mut result__ = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Intl::StringLocaleConvertCase(isolate, s, false, locale).To_String_(&raw mut result__) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}
