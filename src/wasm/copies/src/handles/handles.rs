// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::src::handles::handles::{DirectHandle, DirectHandleFuncData, DirectHandleVector, Handle, Handle_2};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase};
use crate::src::objects::objects::Object;
use crate::src::wasm::c_api::ManagedData;
use crate::src::wasm::wasm_objects::{WasmCapiFunction, WasmExternalFunction};
use rt::{Place as _, Text as _};
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

impl DirectHandle<CppGCManagedBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_func_data(handle: DirectHandleFuncData) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_capi_function(handle: DirectHandle<WasmCapiFunction>) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_external_function(
        handle: DirectHandle<WasmExternalFunction, Handle_2<WasmExternalFunction>>,
    ) -> Self {
        Self { handle: Handle_2::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Object, Handle<Object>> {
    #[inline(always)]
    pub unsafe fn from_handle_managed_data(handle: Handle_2<CppGCManaged<ManagedData>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandleVector<Object, Handle<Object>> {
    #[inline]
    pub unsafe fn empty(&self) -> bool { self.backing.empty() }
}
