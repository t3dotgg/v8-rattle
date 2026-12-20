// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-operators.cc

use crate::include::v8_maybe::Maybe;
use crate::src::common::globals::ArgumentsType;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::handles::handles::{DirectHandle, HandleScope};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn runtime_add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_add_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let lhs = args.at::<Object>(0);
    let rhs = args.at::<Object>(1);
    return_result_or_failure!(Object::add(isolate, lhs, rhs), isolate);
}

pub unsafe fn runtime_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::equals(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_not_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_not_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_not_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::equals(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_strict_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_strict_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_strict_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Object::strict_equals(x, y)).base.base.base,
    )
}

pub unsafe fn runtime_strict_not_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_strict_not_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_strict_not_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!Object::strict_equals(x, y)).base.base.base,
    )
}

pub unsafe fn runtime_reference_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_reference_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_reference_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(x.base.eq(y.base)).base.base.base)
}

pub unsafe fn runtime_less_than(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_less_than_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_less_than_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::less_than(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_greater_than(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_greater_than_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_greater_than_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::greater_than(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_less_than_or_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_less_than_or_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_less_than_or_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::less_than_or_equal(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}

pub unsafe fn runtime_greater_than_or_equal(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_greater_than_or_equal_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_greater_than_or_equal_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let x = DirectHandle::<Object>::from_handle(args.at::<Object>(0));
    let y = DirectHandle::<Object>::from_handle(args.at::<Object>(1));
    let result = Object::greater_than_or_equal(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Maybe::<bool>::from_just(&raw const result)).base.base.base,
    )
}
