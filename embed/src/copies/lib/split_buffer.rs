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
use crate::lib::split_buffer::SplitBufferFnAllocator;
use crate::lib::utility::PairFn_3;

impl rt::Destroy for SplitBufferConstructTransactionFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionFn) {
        SplitBufferConstructTransactionFn::destroy::<
            __split_buffer_pointer_layout<
                *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
            >,
        >(this)
    }
}

impl rt::Destroy
    for SplitBufferAllocator<
        *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut SplitBufferAllocator<
            *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >,
    ) {
        SplitBufferAllocator::<
            *mut PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for __split_buffer<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>,
        >,
    ) {
        __split_buffer::<PairFn_3<Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void>>::destroy(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>) {
        __split_buffer::<unique_ptr<EmbedderGraphNode, default_delete<EmbedderGraphNode>>>::destroy_embedder_graph_node(
            this,
        )
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Task, default_delete<Task>>>) {
        __split_buffer::<unique_ptr<Task, default_delete<Task>>>::destroy_task(this)
    }
}

impl rt::Destroy
    for __split_buffer<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __split_buffer<
            unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>,
        >,
    ) {
        __split_buffer::<unique_ptr<V8InspectorSessionInspectable, default_delete<V8InspectorSessionInspectable>>>::destroy_v8_inspector_session_inspectable(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<SearchMatch, default_delete<SearchMatch>>>) {
        __split_buffer::<unique_ptr<SearchMatch, default_delete<SearchMatch>>>::destroy_search_match(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Domain, default_delete<Domain>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Domain, default_delete<Domain>>>) {
        __split_buffer::<unique_ptr<Domain, default_delete<Domain>>>::destroy_domain(this)
    }
}

impl rt::Destroy for SplitBufferFnAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferFnAllocator) { SplitBufferFnAllocator::destroy(this) }
}
