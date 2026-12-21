// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-numbers.cc

use crate::src::common::globals::AllocationType;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, assign_return_failure_on_exception};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::numbers::conversions::{ConversionFlag, double_to_int32, string_to_double_isolate, string_to_int};
use crate::src::objects::object_predicates::{is_number, is_smi_object};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::Number;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_string_to_number(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_to_number_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_to_number_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let subject = args.at::<String, Handle_2<String>>(0);
    String::to_number_handle(isolate, subject).deref().base
}

/// ES6 18.2.5 parseInt(string, radix) slow path
pub unsafe fn runtime_string_parse_int(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES6 18.2.5 parseInt(string, radix) slow path
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_parse_int_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_parse_int_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let string = args.at::<Object, Handle<Object>>(0);
    let mut radix = args.at::<Object, Handle<Object>>(1);
    // Convert {string} to a String first, and flatten it.
    let mut subject = Handle_2::<String>::new();
    assign_return_failure_on_exception!(isolate, subject.p(), Object::to_string_object_handle(isolate, string));
    subject = String::flatten_isolate_string_handle(isolate, subject, AllocationType::Young);
    // Convert {radix} to Int32.
    if !is_number(radix.deref_object()) {
        assign_return_failure_on_exception!(
            isolate,
            radix.p(),
            Object::to_number_object_handle(isolate, radix),
            Handle<Number>
        );
    }
    let radix32 = double_to_int32(Object::number_value_object(radix.deref_object()));
    if radix32 != 0 && (radix32 < 2 || radix32 > 36) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let result = string_to_int(isolate, DirectHandle::from_handle(subject), radix32);
    isolate.factory().new_number_young(result).deref().base
}

/// ES6 18.2.4 parseFloat(string)
pub unsafe fn runtime_string_parse_float(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    // ES6 18.2.4 parseFloat(string)
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_string_parse_float_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_string_parse_float_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    let subject = <DirectHandle<String>>::from_handle(args.at::<String, Handle_2<String>>(0));
    let value = string_to_double_isolate(isolate, subject, ConversionFlag::ALLOW_TRAILING_JUNK, f64::NAN);
    isolate.factory().new_number_young(value).deref().base
}

pub unsafe fn runtime_number_to_string_slow(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_number_to_string_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_number_to_string_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(1, args.length());
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .number_to_string_with_number(
                DirectHandle::from_handle(args.at::<Object, Handle<Object>>(0)),
                NumberCacheMode::SetOnly,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_float64_to_string_slow(
    args_length: i32,
    args_object: Ptr<usize>,
    isolate: Ptr<Isolate>,
) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_float64_to_string_slow_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_float64_to_string_slow_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(0, args.length());
    // Don't try to canonicalize values. CSA::Float64ToString() machinery
    // does not check the SmiStringCache, so returning values from there
    // will not put an entry to DoubleStringCache.
    let canonicalize = false;
    TaggedObject::from_tagged_impl(
        isolate
            .factory()
            .double_to_string(
                isolate.isolate_data_mut().get_raw_argument::<f64>(0),
                canonicalize,
                NumberCacheMode::SetOnly,
            )
            .deref()
            .base
            .base,
    )
}

pub unsafe fn runtime_max_smi(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_max_smi_impl(args, isolate).ptr()
}

#[inline(always)]
// DCHECK_EQ(0, args.length());
pub unsafe fn runtime_max_smi_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    TaggedObject::from_tagged_impl(Smi::from_int(Smi::MAX_VALUE).base)
}

pub unsafe fn runtime_is_smi(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_is_smi_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_is_smi_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(1, args.length());
    let obj = args.index(0);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(is_smi_object(obj)).base.base.base,
    )
}
