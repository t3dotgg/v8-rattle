// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use std::marker::PhantomData;
use crate::src::d8::async_hooks_wrapper::AsyncHooksWrap;
use crate::src::d8::d8::{ModuleEmbedderData, Worker};
use crate::src::handles::handles::{
    DirectHandle, DirectHandleAsyncHooksWrap, DirectHandleModuleEmbedderData, DirectHandleWorker, Handle, Handle_2,
};
use crate::src::objects::managed::CppGCManaged;
use crate::src::objects::objects::Object;
use rt::{Place as _, Ptr, Text as _};

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_module_embedder_data(handle: DirectHandleModuleEmbedderData) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_async_hooks_wrap(handle: Handle_2<CppGCManaged<AsyncHooksWrap>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_handle_worker(handle: Handle_2<CppGCManaged<Worker>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

/// ----------------------------------------------------------------------------
/// When conservative stack scanning is disabled, DirectHandle is a wrapper
/// around IndirectHandle (i.e. Handle). To preserve conservative stack scanning
/// semantics, DirectHandle be implicitly created from an IndirectHandle, but
/// does not implicitly convert to an IndirectHandle.
rt::leads!(DirectHandleModuleEmbedderData => CppGCManaged<ModuleEmbedderData>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleAsyncHooksWrap => CppGCManaged<AsyncHooksWrap>, |this| this.arrow().arrow().arrow());

rt::leads!(DirectHandleWorker => CppGCManaged<Worker>, |this| this.arrow().arrow().arrow());
