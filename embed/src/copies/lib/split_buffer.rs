// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer
// What libv8.so has in another form than src/copies/lib/split_buffer.rs, or alone.

use super::*;
use crate::include::v8_profiler::EmbedderGraph;
use crate::lib::split_buffer::{SplitBufferFnAllocator, SplitBufferFnPair};

impl rt::Destroy for SplitBufferFnPair {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFnPair) { SplitBufferFnPair::destroy(&*this) }
}

impl rt::Destroy
    for __split_buffer<
        PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
        >,
    ) {
        __split_buffer::<
            PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut EmbedderGraph, *mut rt::c_void)>>,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for SplitBufferAllocator<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
        >,
    ) {
        SplitBufferAllocator::<Ptr<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>>::destroy(&*this)
    }
}

impl rt::Destroy for __split_buffer<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>,
    ) {
        __split_buffer::<PairFn<Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for SplitBufferFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFnAllocator) { SplitBufferFnAllocator::destroy(&*this) }
}
