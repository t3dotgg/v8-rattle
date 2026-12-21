// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-import-wrapper-cache.cc, src/wasm/wasm-import-wrapper-cache.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE};
use crate::lib::memory::{make_shared_with_2_args, shared_ptr};
use crate::lib::optional::optional_2;
use crate::lib::unordered_map::eq;
use crate::lib::utility::pair;
use crate::src::base::hashing::COLLIDING_HASH;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::builtins::builtins::Builtins;
use crate::src::compiler::wasm_compiler::{
    compile_wasm_capi_call_wrapper, compile_wasm_import_call_wrapper, compile_wasm_js_fast_call_wrapper,
};
use crate::src::copies::base::hashing::hash_combine_canonical_type_index;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_code_pointer_table::get_process_wide_wasm_code_pointer_table;
use crate::src::wasm::wasm_engine::get_wasm_engine;
use crate::src::wasm::wasm_objects::use_generic_wasm_to_js_wrapper;
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_wrapper_cache::{ModificationScope, WasmWrapperCache, WasmWrapperHandle};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWrapperCacheKey {
    pub kind: ImportCallKind,
    pub sig: Ptr<CanonicalSig>,
    pub expected_arity: i32,
    pub suspend: Suspend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWrapperCacheKeyHash {
    pub _empty: u8,
}

impl ImportWrapperCacheKeyHash {
    #[inline]
    pub unsafe fn call(self, key: Ptr<ImportWrapperCacheKey>) -> usize {
        if V8_FLAGS.hashes_collide.to_value() {
            return COLLIDING_HASH as usize;
        }
        hash_combine_canonical_type_index(key.kind as u8, key.sig.index(), key.expected_arity)
    }
}

impl ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn new(kind: ImportCallKind, sig: Ptr<CanonicalSig>, expected_arity: i32, suspend: Suspend) -> Self {
        Self { kind, sig, expected_arity, suspend }
    }

    #[inline]
    pub unsafe fn eq(&self, rhs: Ptr<Self>) -> bool {
        self.kind == rhs.kind
            && (self.sig == rhs.sig && (self.expected_arity == rhs.expected_arity && self.suspend == rhs.suspend))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCache {
    pub base: WasmWrapperCache<ImportWrapperCacheKey>,
}

rt::derives!(WasmImportWrapperCache, base: WasmWrapperCache<ImportWrapperCacheKey>);

impl WasmImportWrapperCache {
    #[inline]
    pub unsafe fn construct(&self) {
        <WasmWrapperCache<ImportWrapperCacheKey>>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_IMPORT_WRAPPER_CACHE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { <WasmWrapperCache<ImportWrapperCacheKey>>::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCacheVtable {
    pub compile_wrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCodeKind>,
        *mut WasmImportWrapperCache,
        *mut Isolate,
        *const ImportWrapperCacheKey,
    ),
}

pub static WASM_IMPORT_WRAPPER_CACHE_VTABLE: rt::Const<(rt::VTable<WasmImportWrapperCacheVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmImportWrapperCacheVtable {
            compile_wrapper: |p0, p1, p2, p3| unsafe {
                (*p1).compile_wrapper(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
        },
    },));

impl WasmWrapperHandle {
    pub unsafe fn construct_with_code(&self, code: Ptr<WasmCode>, addr: usize, signature_hash: usize) {
        self.m().code_pointer =
            get_process_wide_wasm_code_pointer_table().allocate_and_initialize_entry(addr, signature_hash);
        self.m().code = AtomicPtr::from_value(code);
        if !code.is_null() {
            code.inc_ref();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(&self, addr: usize, signature_hash: usize) {
        self.m().code_pointer =
            get_process_wide_wasm_code_pointer_table().allocate_and_initialize_entry(addr, signature_hash);
        self.m().code = AtomicPtr::<Ptr<WasmCode>>::from_value(Ptr::null());
    }

    pub unsafe fn destroy(&self) {
        let wasm_code = self.code.load(MEMORY_ORDER_ACQUIRE);
        if !wasm_code.is_null() {
            wasm_code.dec_ref();
            // DCHECK(!should_free);
        }
        get_process_wide_wasm_code_pointer_table().free_entry(self.code_pointer);
    }
}

impl WasmImportWrapperCache {
    pub unsafe fn builtin_for_wrapper(&self, key: Ptr<ImportWrapperCacheKey>) -> optional_2<i32> {
        if !matches!(key.kind, ImportCallKind::JSFunction) {
            return optional_2::new();
        }
        if !is_js_compatible_signature(key.sig) {
            return optional_2::from_value(builtin::WasmToJsWrapperInvalidSig);
        }
        if use_generic_wasm_to_js_wrapper(key.kind, key.sig, key.suspend) {
            return optional_2::from_value(builtin::WasmToJsWrapperAsm);
        }
        optional_2::new()
    }

    pub unsafe fn get(
        &self,
        isolate: Ptr<Isolate>,
        cache_key: Ptr<ImportWrapperCacheKey>,
    ) -> shared_ptr<WasmWrapperHandle> {
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
            // If we have an entry already, just return that.
            let it = self.entry_map.find_mut(cache_key);
            if !eq(it, self.entry_map.end_mut()) {
                let mut handle = it.second.lock();
                let _handle = rt::guard(handle.p());
                if handle.to_bool() {
                    core::mem::forget(_handle);
                    return handle;
                }
            }
            // Check if we should use a builtin.
            let builtin = self.builtin_for_wrapper(cache_key);
            if builtin.to_bool() {
                let call_target = Builtins::EmbeddedEntryOf(*builtin.deref_mut());
                const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
                let mut wrapper_handle = make_shared_with_2_args::<WasmWrapperHandle, _, _, _, _>(
                    call_target,
                    cache_key.sig.signature_hash(),
                );
                let _wrapper_handle = rt::guard(wrapper_handle.p());
                self.entry_map.index_copy(cache_key).assign(wrapper_handle);
                core::mem::forget(_wrapper_handle);
                return wrapper_handle;
            }
        }
        // Fall back to compile a new wrapper.
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        self.compile_wrapper(parts, isolate, cache_key);
        let _parts = rt::guard(parts);
        let result = parts.first.p();
        let code_kind = parts.second.p();
        rt::object!(t = WasmCompilationResult::construct_move(result));
        self.cache_compiled_wrapper(isolate, t, *code_kind, *cache_key, shared_ptr::from_ptrrtcvoid(Ptr::null()))
    }

    pub unsafe fn has_code_for_testing(
        &self,
        kind: ImportCallKind,
        sig: Ptr<CanonicalSig>,
        expected_arity: i32,
        suspend: Suspend,
    ) -> bool {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        let cache_key = ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend);
        let it = self.entry_map.find_mut(cache_key.p());
        if eq(it, self.entry_map.end_mut()) {
            return false;
        }
        rt::scoped!(shared_ptr<WasmWrapperHandle>, handle = it.second.lock());
        if !handle.to_bool() {
            return false;
        }
        handle.has_code()
    }

    pub unsafe fn compile_wrapper(
        &self,
        ret: Ptr<pair<WasmCompilationResult, WasmCodeKind>>,
        isolate: Ptr<Isolate>,
        cache_key: Ptr<ImportWrapperCacheKey>,
    ) {
        rt::object!(result = WasmCompilationResult::construct());
        let mut code_kind = WasmCodeKind::WasmFunction;
        match cache_key.kind {
            ImportCallKind::LinkError
            | ImportCallKind::WasmToWasm
            | ImportCallKind::ReexportedJSFunction
            | ImportCallKind::WasmToJSFastApi => {
                unreachable!();
            }
            ImportCallKind::JSFunction | ImportCallKind::UseCallBuiltin | ImportCallKind::RuntimeTypeError => {
                {
                    rt::object!(
                        WasmCompilationResult,
                        t = compile_wasm_import_call_wrapper(
                            cache_key.kind,
                            cache_key.sig,
                            cache_key.expected_arity,
                            cache_key.suspend
                        )
                    );
                    result.assign_move(t);
                }
                code_kind = WasmCodeKind::WasmToJsWrapper;
            }
            ImportCallKind::WasmToCapi => {
                {
                    rt::object!(WasmCompilationResult, t = compile_wasm_capi_call_wrapper(cache_key.sig));
                    result.assign_move(t);
                }
                code_kind = WasmCodeKind::WasmToCapiWrapper;
            }
        }
        ret.construct_with_u1(result, code_kind.p());
    }

    pub unsafe fn compile_wasm_js_fast_call_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        callable: DirectHandle<JSReceiver>,
        sig: Ptr<CanonicalSig>,
    ) -> shared_ptr<WasmWrapperHandle> {
        // Note: the wrapper we're about to compile is specific to this
        // instantiation, so it cannot be shared.
        rt::object!(WasmCompilationResult, result = compile_wasm_js_fast_call_wrapper(sig, callable));
        let mut wrapper_handle =
            make_shared_with_2_args::<WasmWrapperHandle, _, _, _, _>(NULL_ADDRESS, sig.signature_hash());
        let _wrapper_handle = rt::guard(wrapper_handle.p());
        let wasm_code: Ptr<WasmCode> = {
            rt::scoped!(
                ModificationScope<ImportWrapperCacheKey>,
                cache_scope = <ModificationScope<ImportWrapperCacheKey>>::new(self.p().cast())
            );
            rt::object!(t = WasmCompilationResult::construct_move(result));
            cache_scope.add_wrapper(
                t,
                WasmCodeKind::WasmToJsWrapper,
                sig.signature_hash(),
                shared_ptr::new_copy(wrapper_handle),
            )
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        wasm_code.maybe_print();
        isolate.counters().wasm_generated_code_size().increment(wasm_code.instructions().length());
        isolate.counters().wasm_reloc_size().increment(wasm_code.reloc_info().length());
        if get_wasm_engine().log_wrapper_code(wasm_code) {
            // Log the code immediately in the current isolate.
            get_wasm_engine().log_outstanding_codes_for_isolate(isolate);
        }
        core::mem::forget(_wrapper_handle);
        wrapper_handle
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_import_wrapper_cache.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
