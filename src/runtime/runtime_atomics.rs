// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-atomics.cc

use crate::src::base::logging::unreachable;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::TaggedObject;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

pub unsafe fn runtime_atomics_load64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_load64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_load64_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_store64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_store64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_store64_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_exchange(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_exchange_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_exchange_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_compare_exchange(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_compare_exchange_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_compare_exchange_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_add_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_add_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject { unreachable!() }

pub unsafe fn runtime_atomics_sub(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_sub_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_sub_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject { unreachable!() }

pub unsafe fn runtime_atomics_and(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_and_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_and_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject { unreachable!() }

pub unsafe fn runtime_atomics_or(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_or_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_or_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject { unreachable!() }

pub unsafe fn runtime_atomics_xor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
    rt::dcheck!(Isolate::is_on_central_stack(isolate));
    let args = RuntimeArguments::new(args_length, args_object);
    runtime_atomics_xor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_xor_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject { unreachable!() }
