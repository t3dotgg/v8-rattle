// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles.h

use crate::lib::vector::VectorObjectDirectHandleUncheckedAllocator;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, Handle};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedBase};
use crate::src::objects::objects::Object;
use crate::src::wasm::c_api::{FuncData, ManagedData};
use crate::src::wasm::wasm_objects::{WasmCapiFunction, WasmExternalFunction};

impl DirectHandle<CppGCManagedBase> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_func_data(handle: DirectHandle<CppGCManaged<FuncData>>) -> Self {
        Self {
            handle: Handle::<CppGCManagedBase>::from_handle::<CppGCManaged<FuncData>>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<JSFunction> {
    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_capi_function(handle: DirectHandle<WasmCapiFunction>) -> Self {
        Self {
            handle: Handle::<JSFunction>::from_handle::<WasmCapiFunction>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }

    #[inline(always)]
    pub unsafe fn from_direct_handle_wasm_external_function(handle: DirectHandle<WasmExternalFunction>) -> Self {
        Self {
            handle: Handle::<JSFunction>::from_handle::<WasmExternalFunction>(handle.handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandle<Object> {
    #[inline(always)]
    pub unsafe fn from_handle_managed_data(handle: Handle<CppGCManaged<ManagedData>>) -> Self {
        Self {
            handle: Handle::<Object>::from_handle::<CppGCManaged<ManagedData>>(handle),
            _of: std::marker::PhantomData,
        }
    }
}

impl DirectHandleVector<Object> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        VectorObjectDirectHandleUncheckedAllocator::empty(&raw const (*this).backing)
    }
}
