// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::objects::Object;

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_module_embedder_data(
        handle: DirectHandle<CppGCManaged<ModuleEmbedderData>>,
    ) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<CppGCManaged<ModuleEmbedderData>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_async_hooks_wrap(handle: Handle<CppGCManaged<AsyncHooksWrap>>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<CppGCManaged<AsyncHooksWrap>>(handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_handle_worker(handle: Handle<CppGCManaged<Worker>>) -> Self {
        Self { handle: Handle::<Object>::from_handle::<CppGCManaged<Worker>>(handle), _of: std::marker::PhantomData }
    }
}
