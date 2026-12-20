// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/compilation-environment-inl.h, src/wasm/compilation-environment.h

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::memory::{Delete, OperatorDelete_2, shared_ptr};
use crate::lib::optional::optional;
use crate::src::base::vector::ConstVector;
use crate::src::wasm::wasm_code_coverage::WasmModuleCoverageData;
use crate::src::wasm::wasm_code_manager::{FastApiData, NativeModule};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule, WireBytesRef};

/// The {CompilationEnv} encapsulates the module data that is used during
/// compilation. CompilationEnvs are shareable across multiple compilations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEnv {
    /// A pointer to the decoded module's static representation.
    pub module: *const WasmModule,
    /// Features enabled for this compilation.
    pub enabled_features: WasmEnabledFeatures,
    pub fast_api_data: shared_ptr<[FastApiData; 0], *mut FastApiData>,
    pub module_coverage_data: shared_ptr<WasmModuleCoverageData>,
}

impl CompilationEnv {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            module: (*other).module,
            enabled_features: (*other).enabled_features,
            fast_api_data: shared_ptr::<[FastApiData; 0], *mut FastApiData>::new_copy((*other).fast_api_data),
            module_coverage_data: <shared_ptr<WasmModuleCoverageData>>::new_move(
                &raw mut (*other).module_coverage_data,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<WasmModuleCoverageData>>::destroy(&raw mut (*this).module_coverage_data);
        shared_ptr::<[FastApiData; 0], *mut FastApiData>::destroy(&raw mut (*this).fast_api_data);
    }
}

rt::forward!(CompilationEnv as NewWithZone<*mut CompilationEnv, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(CompilationEnv as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl CompilationEnv {
    #[inline]
    pub unsafe fn new(
        module: *const WasmModule,
        enabled_features: WasmEnabledFeatures,
        mut fast_api_data: shared_ptr<[FastApiData; 0], *mut FastApiData>,
        mut module_coverage_data: shared_ptr<WasmModuleCoverageData>,
    ) -> Self {
        let _fast_api_data = rt::guard(&raw mut fast_api_data);
        let _module_coverage_data = rt::guard(&raw mut module_coverage_data);
        Self {
            module,
            enabled_features,
            fast_api_data: shared_ptr::<[FastApiData; 0], *mut FastApiData>::new_move(&raw mut fast_api_data),
            module_coverage_data: <shared_ptr<WasmModuleCoverageData>>::new_move(&raw mut module_coverage_data),
        }
    }
}

impl rt::Destroy for CompilationEnv {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationEnv) { CompilationEnv::destroy(this) }
}

/// The wire bytes are either owned by the StreamingDecoder, or (after streaming)
/// by the NativeModule. This class abstracts over the storage location.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesStorage {
    pub vptr: *const rt::Table,
}

impl WireBytesStorage {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(WIRE_BYTES_STORAGE_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn get_code(this: *const Self, p1: WireBytesRef) -> ConstVector<u8> {
        ((**(this as *const *const WireBytesStorageVtable)).get_code)(this, rt::same_bytes(p1))
    }

    /// Returns the ModuleWireBytes corresponding to the underlying module if
    /// available. Not supported if the wire bytes are owned by a StreamingDecoder.
    #[inline(always)]
    pub unsafe fn get_module_bytes(this: *const Self) -> optional<ModuleWireBytes> {
        ((**(this as *const *const WireBytesStorageVtable)).get_module_bytes)(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WireBytesStorageVtable {
    pub destroy: unsafe fn(*mut WireBytesStorage),
    pub delete: unsafe fn(*mut WireBytesStorage),
    pub get_code: unsafe fn(*const WireBytesStorage, usize) -> ConstVector<u8>,
    pub get_module_bytes: unsafe fn(*const WireBytesStorage) -> optional<ModuleWireBytes>,
}

pub static WIRE_BYTES_STORAGE_VTABLE: rt::Const<(rt::VTable<WireBytesStorageVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WireBytesStorageVtable {
        destroy: WireBytesStorage::destroy,
        delete: |p0| unsafe {
            WireBytesStorage::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_code: |p0, p1| rt::pure_virtual(),
        get_module_bytes: |p0| rt::pure_virtual(),
    },
},));

/// Callbacks will receive either {FailedCompilation} or
/// {FinishedBlockingCompilation}.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompilationEvent {
    FinishedBlockingCompilation,
    FinishedCompilationChunk,
    FailedCompilation,
}

impl CompilationEvent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::FailedCompilation as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEventCallback {
    pub vptr: *const rt::Table,
}

impl CompilationEventCallback {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(COMPILATION_EVENT_CALLBACK_VTABLE) } }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReleaseAfterFinalEvent {
    ReleaseAfterFinalEvent = 1,
    KeepAfterFinalEvent = 0,
}

impl CompilationEventCallback {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const CompilationEventCallbackVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline(always)]
    pub unsafe fn call(this: *mut Self, event: CompilationEvent) {
        ((**(this as *const *const CompilationEventCallbackVtable)).call)(this, event as u8)
    }
}

impl ReleaseAfterFinalEvent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ReleaseAfterFinalEvent as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CompilationEventCallback {
    #[inline(always)]
    pub unsafe fn dyn_release_after_final_event(this: *mut Self) -> ReleaseAfterFinalEvent {
        ReleaseAfterFinalEvent::from_raw(
            ((**(this as *const *const CompilationEventCallbackVtable)).release_after_final_event)(this)
        )
    }

    /// Tells the module compiler whether to keep or to release a callback when the
    /// compilation state finishes all compilation units. Most callbacks should be
    /// released, that's why there is a default implementation, but the callback
    /// for code caching with dynamic tiering has to stay alive.
    #[inline]
    pub unsafe fn release_after_final_event(this: *mut Self) -> ReleaseAfterFinalEvent {
        ReleaseAfterFinalEvent::ReleaseAfterFinalEvent
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompilationEventCallbackVtable {
    pub destroy: unsafe fn(*mut CompilationEventCallback),
    pub delete: unsafe fn(*mut CompilationEventCallback),
    pub call: unsafe fn(*mut CompilationEventCallback, u8),
    pub release_after_final_event: unsafe fn(*mut CompilationEventCallback) -> u8,
}

pub static COMPILATION_EVENT_CALLBACK_VTABLE: rt::Const<(rt::VTable<CompilationEventCallbackVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CompilationEventCallbackVtable {
            destroy: CompilationEventCallback::destroy,
            delete: |p0| unsafe {
                CompilationEventCallback::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            call: |p0, p1| rt::pure_virtual(),
            release_after_final_event: |p0| unsafe { CompilationEventCallback::release_after_final_event(p0) as u8 },
        },
    },));

rt::forward!(CompilationEventCallback as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) { rt::operator_delete(ptr); }
}

rt::forward!(CompilationState as OperatorDelete_2: operator_delete(ptr: *mut rt::c_void) = Self::operator_delete);

impl CompilationEnv {
    // Include the non-inl header before the rest of the headers.

    /// Create a {CompilationEnv} object for compilation. The caller has to ensure
    /// that the {WasmModule} pointer stays valid while the {CompilationEnv} is
    /// being used.
    #[inline]
    pub unsafe fn for_module(native_module: *const NativeModule) -> Self {
        Self::new(
            NativeModule::module(native_module),
            NativeModule::enabled_features(native_module),
            shared_ptr::<[FastApiData; 0], *mut FastApiData>::new_copy(*NativeModule::fast_api_data(native_module)),
            <shared_ptr<WasmModuleCoverageData>>::new_copy(*NativeModule::coverage_data(native_module)),
        )
    }
}
