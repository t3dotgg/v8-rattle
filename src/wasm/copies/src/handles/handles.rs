// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use std::marker::PhantomData;
use crate::lib::vector::VectorObjectDirectHandleUnchecked;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase};
use crate::src::objects::objects::Object;
use crate::src::wasm::c_api::{FuncData, ManagedData};
use crate::src::wasm::wasm_objects::{WasmCapiFunction, WasmExternalFunction};

impl DirectHandle<CppGCManagedBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_func_data(handle: DirectHandle<CppGCManaged<FuncData>>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_capi_function(handle: DirectHandle<WasmCapiFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_external_function(handle: DirectHandle<WasmExternalFunction>) -> Self {
        Self { handle: Handle::from_handle(handle.handle), _of: PhantomData }
    }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_managed_data(handle: Handle<CppGCManaged<ManagedData>>) -> Self {
        Self { handle: Handle::from_handle(handle), _of: PhantomData }
    }
}

impl DirectHandleVector<Object> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        VectorObjectDirectHandleUnchecked::empty(&raw const (*this).backing)
    }
}
