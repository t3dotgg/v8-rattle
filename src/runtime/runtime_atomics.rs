// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-atomics.cc

use crate::src::base::logging::V8_Fatal;
use crate::src::execution::arguments::RuntimeArguments;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::Tagged_Object;

pub unsafe fn Runtime_AtomicsLoad64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsLoad64(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsLoad64(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsStore64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsStore64(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsStore64(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsExchange(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsExchange(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsExchange(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsCompareExchange(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsCompareExchange(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsCompareExchange(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsAdd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsAdd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsAdd(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsSub(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsSub(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsSub(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsAnd(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsAnd(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsAnd(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsOr(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsOr(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsOr(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn Runtime_AtomicsXor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = RuntimeArguments::new(args_length, args_object);
    __RT_impl_Runtime_AtomicsXor(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn __RT_impl_Runtime_AtomicsXor(args: RuntimeArguments, isolate: *mut Isolate) -> Tagged_Object {
    rt::fatal!(V8_Fatal, c"unreachable code")
}
