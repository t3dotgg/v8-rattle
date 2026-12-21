// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-operators.cc

use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::{Isolate, return_result_or_failure};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedObject;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_add(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_add_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_add_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let lhs = args.at::<Object, Handle<Object>>(0);
    let rhs = args.at::<Object, Handle<Object>>(1);
    return_result_or_failure!(isolate, Object::add(isolate, lhs, rhs));
}

pub unsafe fn runtime_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::equals(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_not_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_not_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_not_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::equals(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_strict_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_strict_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_strict_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(Object::strict_equals(x, y)).base.base.base,
    )
}

pub unsafe fn runtime_strict_not_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_strict_not_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_strict_not_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(!Object::strict_equals(x, y)).base.base.base,
    )
}

pub unsafe fn runtime_reference_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_reference_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_reference_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    // DCHECK_EQ(2, args.length());
    let x = args.index(0);
    let y = args.index(1);
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).boolean_value(x.eq(y.base)).base.base.base)
}

pub unsafe fn runtime_less_than(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_less_than_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_less_than_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::less_than(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_greater_than(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_greater_than_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_greater_than_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::greater_than(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_less_than_or_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_less_than_or_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_less_than_or_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::less_than_or_equal(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}

pub unsafe fn runtime_greater_than_or_equal(args_length: i32, args_object: Ptr<usize>, isolate: Ptr<Isolate>) -> usize {
    rt::dcheck!(isolate.context().base.is_null() || is_context_heap_object(isolate.context().base));
    rt::dcheck!(isolate.is_on_central_stack());
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_greater_than_or_equal_impl(args, isolate).ptr()
}

#[inline(always)]
pub unsafe fn runtime_greater_than_or_equal_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // DCHECK_EQ(2, args.length());
    let x = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(0));
    let y = DirectHandle::<Object, Handle<Object>>::from_handle(args.at::<Object, Handle<Object>>(1));
    let result = Object::greater_than_or_equal(isolate, x, y);
    if result.is_nothing() {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    TaggedObject::from_tagged_impl(
        ReadOnlyRoots::from_isolate(isolate).boolean_value(result.from_just()).base.base.base,
    )
}
