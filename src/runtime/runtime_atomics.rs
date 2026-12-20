// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-atomics.cc

use crate::src::base::logging::unreachable;
use crate::src::common::globals::ArgumentsType;
use crate::src::execution::arguments::Arguments;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::TaggedObject;

pub unsafe fn runtime_atomics_load64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_load64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_load64_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_store64(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_store64_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_store64_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_exchange(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_exchange_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_exchange_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_compare_exchange(
    args_length: i32,
    args_object: *mut usize,
    isolate: *mut Isolate,
) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_compare_exchange_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_compare_exchange_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_add(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_add_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_add_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_sub(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_sub_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_sub_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_and(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_and_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_and_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_or(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_or_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_or_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}

pub unsafe fn runtime_atomics_xor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
    let args = Arguments::<{ ArgumentsType::Runtime as i32 }>::new(args_length, args_object);
    runtime_atomics_xor_impl(args, isolate).base.ptr()
}

#[inline(always)]
pub unsafe fn runtime_atomics_xor_impl(
    args: Arguments<{ ArgumentsType::Runtime as i32 }>,
    isolate: *mut Isolate,
) -> TaggedObject {
    unreachable!()
}
