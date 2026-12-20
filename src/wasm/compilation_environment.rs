// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/compilation-environment-inl.h, src/wasm/compilation-environment.h

use crate::lib::__memory::shared_ptr::{shared_ptr, shared_ptr_FastApiData_array};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};

impl CompilationEnv {
    // Include the non-inl header before the rest of the headers.

    /// Create a {CompilationEnv} object for compilation. The caller has to ensure
    /// that the {WasmModule} pointer stays valid while the {CompilationEnv} is
    /// being used.
    #[inline]
    pub unsafe fn ForModule(native_module: *const NativeModule) -> Self {
        Self::new_WasmModule_ptr(
            NativeModule::module(native_module),
            NativeModule::enabled_features(native_module),
            shared_ptr_FastApiData_array::__Cr_new_T_d58d3(*NativeModule::fast_api_data(native_module)),
            shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr_new_T_d58d3(
                *NativeModule::coverage_data(native_module),
            ),
        )
    }
}

/// The {CompilationEnv} encapsulates the module data that is used during
/// compilation. CompilationEnvs are shareable across multiple compilations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEnv {
    /// A pointer to the decoded module's static representation.
    pub module: *const WasmModule,
    /// Features enabled for this compilation.
    pub enabled_features: WasmEnabledFeatures,
    pub fast_api_data: shared_ptr_FastApiData_array,
    pub module_coverage_data: shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData>,
}

impl rt::Destroy for CompilationEnv {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationEnv) { CompilationEnv::dtor(this) }
}

impl CompilationEnv {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            module: (*p1).module,
            enabled_features: (*p1).enabled_features,
            fast_api_data: shared_ptr_FastApiData_array::__Cr_new_T_d58d3((*p1).fast_api_data),
            module_coverage_data: shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr_new_T_8c1f9(
                &raw mut (*p1).module_coverage_data,
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::dtor(&raw mut (*this).module_coverage_data);
        shared_ptr_FastApiData_array::dtor(&raw mut (*this).fast_api_data);
    }

    #[inline]
    pub unsafe fn new_WasmModule_ptr(
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        mut fast_api_data: shared_ptr_FastApiData_array,
        mut module_coverage_data: shared_ptr<WasmModuleCoverageData, *mut WasmModuleCoverageData>,
    ) -> Self {
        let _fast_api_data = rt::guard(&raw mut fast_api_data);
        let _module_coverage_data = rt::guard(&raw mut module_coverage_data);
        Self {
            module,
            enabled_features,
            fast_api_data: shared_ptr_FastApiData_array::__Cr_new_T_8c1f9(&raw mut fast_api_data),
            module_coverage_data: shared_ptr::<WasmModuleCoverageData, *mut WasmModuleCoverageData>::__Cr_new_T_8c1f9(
                &raw mut module_coverage_data,
            ),
        }
    }
}

/// The wire bytes are either owned by the StreamingDecoder, or (after streaming)
/// by the NativeModule. This class abstracts over the storage location.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesStorage_vtable {
    pub destroy: unsafe fn(*mut WireBytesStorage),
    pub delete: unsafe fn(*mut WireBytesStorage),
    pub GetCode: unsafe fn(*const WireBytesStorage, usize) -> base_Vector_d161b<u8>,
    pub GetModuleBytes: unsafe fn(*const WireBytesStorage) -> __Cr_optional_15d95<ModuleWireBytes>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesStorage {
    pub vptr: *const rt::Table,
}

pub static WireBytesStorage_VTABLE: rt::Const<(rt::VTable<WireBytesStorage_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WireBytesStorage_vtable {
        destroy: WireBytesStorage::dtor,
        delete: |p0| unsafe {
            WireBytesStorage::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetCode: |p0, p1| rt::pure_virtual(),
        GetModuleBytes: |p0| rt::pure_virtual(),
    },
},));

impl WireBytesStorage {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const WireBytesStorage_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// Callbacks will receive either {kFailedCompilation} or
/// {kFinishedBlockingCompilation}.
pub type CompilationEvent = u8;
pub mod compilation_event {
    pub const kFinishedBlockingCompilation: u8 = 0;
    pub const kFinishedCompilationChunk: u8 = 1;
    pub const kFailedCompilation: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEventCallback_vtable {
    pub destroy: unsafe fn(*mut CompilationEventCallback),
    pub delete: unsafe fn(*mut CompilationEventCallback),
    pub call: unsafe fn(*mut CompilationEventCallback, CompilationEvent),
    pub release_after_final_event:
        unsafe fn(*mut CompilationEventCallback) -> CompilationEventCallback_ReleaseAfterFinalEvent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEventCallback {
    pub vptr: *const rt::Table,
}

pub static CompilationEventCallback_VTABLE: rt::Const<(rt::VTable<CompilationEventCallback_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationEventCallback_vtable {
            destroy: CompilationEventCallback::dtor,
            delete: |p0| unsafe {
                CompilationEventCallback::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            call: |p0, p1| rt::pure_virtual(),
            release_after_final_event: CompilationEventCallback::release_after_final_event,
        },
    },));

impl CompilationEventCallback {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const CompilationEventCallback_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

pub type CompilationEventCallback_ReleaseAfterFinalEvent = bool;
impl CompilationEventCallback {
    pub const kReleaseAfterFinalEvent: CompilationEventCallback_ReleaseAfterFinalEvent = true;
    pub const kKeepAfterFinalEvent: CompilationEventCallback_ReleaseAfterFinalEvent = false;

    /// Tells the module compiler whether to keep or to release a callback when the
    /// compilation state finishes all compilation units. Most callbacks should be
    /// released, that's why there is a default implementation, but the callback
    /// for code caching with dynamic tiering has to stay alive.
    #[inline]
    pub unsafe fn release_after_final_event(this: *mut Self) -> CompilationEventCallback_ReleaseAfterFinalEvent {
        Self::kReleaseAfterFinalEvent
    }
}

/// The implementation of {CompilationState} lives in module-compiler.cc.
/// This is the PIMPL interface to that private class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationState {
    pub _empty: u8,
}

impl CompilationState {
    /// Override {operator delete} to avoid implicit instantiation of {operator
    /// delete} with {size_t} argument. The {size_t} argument would be incorrect.
    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { rt::operator_delete(ptr); }
}
