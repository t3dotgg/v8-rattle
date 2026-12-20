// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/maybe-handles-inl.h, src/handles/maybe-handles.h

use crate::src::base::logging::V8_Fatal;
use crate::src::handles::handles::{
    DirectHandle_WasmExportedFunction, DirectHandle_WasmMemoryObject, HandleBase, Handle_WasmExportedFunction,
    Handle_WasmMemoryObject,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_WasmMemoryObject, MaybeHandle_WasmMemoryObject};

impl MaybeHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmExportedFunction(self, out: *mut DirectHandle_WasmExportedFunction) -> bool {
        if self.base.location_.is_null() {
            *out = DirectHandle_WasmExportedFunction::null();
            false
        } else {
            *out = DirectHandle_WasmExportedFunction::new_WasmExportedFunction(
                Handle_WasmExportedFunction::new_usize_ptr(self.base.location_),
            );
            true
        }
    }
}

// ----------------------------------------------------------------------------
// A Handle can be converted into a MaybeHandle. Converting a MaybeHandle
// into a Handle requires checking that it does not point to nullptr. This
// ensures nullptr checks before use.
//
// Also note that MaybeHandles do not provide default equality comparison or
// hashing operators on purpose. Such operators would be misleading, because
// intended semantics is ambiguous between handle location and object identity.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeHandle_WasmExportedFunction {
    pub base: HandleBase,
}

impl MaybeHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: HandleBase::new(std::ptr::null_mut::<usize>()) } }

    // Constructor for handling automatic up casting from Handle.
    // Ex. Handle<JSArray> can be passed when MaybeHandle<Object> is expected.
    #[inline(always)]
    pub unsafe fn new_WasmExportedFunction(handle: Handle_WasmExportedFunction) -> Self { Self { base: handle.base } }

    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn Check(self) {
        rt::check!(!self.base.is_null(), V8_Fatal, c"!is_null()");
    }
}

impl MaybeHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmExportedFunction {
        self.Check();
        Handle_WasmExportedFunction::new_usize_ptr(self.base.location_)
    }
}

impl MaybeHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> Handle_WasmMemoryObject {
        self.Check();
        Handle_WasmMemoryObject::new_usize_ptr(self.base.location_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeDirectHandle_WasmExportedFunction {
    pub handle_: MaybeHandle_WasmExportedFunction,
}

impl MaybeDirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { handle_: MaybeHandle_WasmExportedFunction::new() } }

    #[inline(always)]
    pub unsafe fn new_WasmExportedFunction(handle: Handle_WasmExportedFunction) -> Self {
        Self { handle_: MaybeHandle_WasmExportedFunction::new_WasmExportedFunction(handle) }
    }

    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmExportedFunction {
        DirectHandle_WasmExportedFunction::new_WasmExportedFunction(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmMemoryObject {
    #[inline(always)]
    pub unsafe fn ToHandleChecked(self) -> DirectHandle_WasmMemoryObject {
        DirectHandle_WasmMemoryObject::new_WasmMemoryObject(self.handle_.ToHandleChecked())
    }
}

impl MaybeDirectHandle_WasmExportedFunction {
    #[inline(always)]
    pub unsafe fn ToHandle_WasmExportedFunction(self, out: *mut DirectHandle_WasmExportedFunction) -> bool {
        self.handle_.ToHandle_WasmExportedFunction(out)
    }
}
