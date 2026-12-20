// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-import-wrapper-cache.cc, src/wasm/wasm-import-wrapper-cache.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::Eq;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::memory::{make_shared_0_2, shared_ptr, weak_ptr};
use crate::lib::optional::optional;
use crate::lib::unordered_map::{UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey, eq};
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
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCodeKind};
use crate::src::wasm::wasm_code_pointer_table::{WasmCodePointerTable, get_process_wide_wasm_code_pointer_table};
use crate::src::wasm::wasm_engine::{WasmEngine, get_wasm_engine};
use crate::src::wasm::wasm_objects::use_generic_wasm_to_js_wrapper;
use crate::src::wasm::wasm_opcodes::is_js_compatible_signature;
use crate::src::wasm::wasm_wrapper_cache::{ModificationScope, WasmWrapperCache, WasmWrapperHandle};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWrapperCacheKey {
    pub kind: ImportCallKind,
    pub sig: *const CanonicalSig,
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
    pub unsafe fn call(self, key: *const ImportWrapperCacheKey) -> usize {
        if V8_FLAGS.hashes_collide.to_bool() {
            return COLLIDING_HASH as usize;
        }
        hash_combine_canonical_type_index((*key).kind as u8, CanonicalSig::index((*key).sig), (*key).expected_arity)
    }
}

impl ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn new(kind: ImportCallKind, sig: *const CanonicalSig, expected_arity: i32, suspend: Suspend) -> Self {
        Self { kind, sig, expected_arity, suspend }
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, rhs: *const Self) -> bool {
        (*this).kind == (*rhs).kind
            && ((*this).sig == (*rhs).sig
                && ((*this).expected_arity == (*rhs).expected_arity && (*this).suspend == (*rhs).suspend))
    }
}

rt::forward!(ImportWrapperCacheKey as Eq: eq(this: *const Self, rhs: *const Self) -> bool = Self::eq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCache {
    pub base: WasmWrapperCache<ImportWrapperCacheKey>,
}

impl WasmImportWrapperCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <WasmWrapperCache<ImportWrapperCacheKey>>::construct(this as *mut WasmWrapperCache<ImportWrapperCacheKey>);
        (*this).base.vptr = rt::table!(WASM_IMPORT_WRAPPER_CACHE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <WasmWrapperCache<ImportWrapperCacheKey>>::destroy(this as *mut WasmWrapperCache<ImportWrapperCacheKey>);
    }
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
        type_info: std::ptr::null(),
        slots: WasmImportWrapperCacheVtable { compile_wrapper: WasmImportWrapperCache::compile_wrapper },
    },));

impl WasmWrapperHandle {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct_with_code(this: *mut Self, code: *mut WasmCode, addr: usize, signature_hash: usize) {
        (*this).code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            addr,
            signature_hash,
        );
        (*this).code = AtomicPtr::<*mut WasmCode>::from_d(code);
        if !code.is_null() {
            WasmCode::inc_ref(code);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn construct(this: *mut Self, addr: usize, signature_hash: usize) {
        (*this).code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            addr,
            signature_hash,
        );
        (*this).code = AtomicPtr::<*mut WasmCode>::from_d(std::ptr::null_mut::<WasmCode>());
    }

    pub unsafe fn destroy(this: *mut Self) {
        let wasm_code = __atomic_base::<*mut WasmCode, __cxx_atomic_base_impl<*mut WasmCode>>::load(
            &raw const (*this).code.base,
            MEMORY_ORDER_ACQUIRE,
        );
        if !wasm_code.is_null() {
            WasmCode::dec_ref(wasm_code);
        }
        WasmCodePointerTable::free_entry(get_process_wide_wasm_code_pointer_table(), (*this).code_pointer);
    }
}

rt::forward!(WasmWrapperHandle as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl WasmImportWrapperCache {
    pub unsafe fn builtin_for_wrapper(this: *mut Self, key: *const ImportWrapperCacheKey) -> optional<i32> {
        if !matches!((*key).kind, ImportCallKind::JSFunction) {
            return optional::<i32>::new_2();
        }
        if !is_js_compatible_signature((*key).sig) {
            return optional::from_v(builtin::WasmToJsWrapperInvalidSig);
        }
        if use_generic_wasm_to_js_wrapper((*key).kind, (*key).sig, (*key).suspend) {
            return optional::from_v(builtin::WasmToJsWrapperAsm);
        }
        optional::<i32>::new_2()
    }

    pub unsafe fn get(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const ImportWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle> {
        {
            let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).base.mutex));
            // If we have an entry already, just return that.
            let it = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::find_mut(
                &raw mut (*this).base.entry_map,
                cache_key,
            );
            if !eq::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::end_mut(&raw mut (*this).base.entry_map),
            ) {
                let mut handle = weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second);
                let _handle = rt::guard(&raw mut handle);
                if handle.to_bool() {
                    core::mem::forget(_handle);
                    return handle;
                }
            }
            // Check if we should use a builtin.
            let mut builtin = Self::builtin_for_wrapper(this, cache_key);
            if builtin.to_bool() {
                let call_target = Builtins::EmbeddedEntryOf(*optional::<i32>::deref_mut(&raw mut builtin));
                const { assert!(Builtins::kAllBuiltinsAreIsolateIndependent) };
                let mut wrapper_handle = make_shared_0_2::<usize, usize, WasmWrapperHandle, *mut usize, usize>(
                    call_target,
                    CanonicalSig::signature_hash((*cache_key).sig),
                );
                let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
                weak_ptr::<WasmWrapperHandle>::assign(
                    UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::index_copy(
                        &raw mut (*this).base.entry_map,
                        cache_key,
                    ),
                    wrapper_handle,
                );
                core::mem::forget(_wrapper_handle);
                return wrapper_handle;
            }
        }
        // Fall back to compile a new wrapper.
        rt::local!(parts, pair<WasmCompilationResult, WasmCodeKind>);
        Self::compile_wrapper(parts, this, isolate, cache_key);
        let _parts = rt::guard(parts);
        let result = &raw mut (*parts).first;
        let code_kind = &raw mut (*parts).second;
        {
            rt::temp!(t, WasmCompilationResult);
            WasmCompilationResult::construct_move(t.p(), result);
            <WasmWrapperCache<ImportWrapperCacheKey>>::cache_compiled_wrapper(
                this as *mut WasmWrapperCache<ImportWrapperCacheKey>,
                isolate,
                t.live(),
                *code_kind,
                *cache_key,
                <shared_ptr<WasmWrapperHandle>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            )
        }
    }

    pub unsafe fn has_code_for_testing(
        this: *mut Self,
        kind: ImportCallKind,
        sig: *const CanonicalSig,
        expected_arity: i32,
        suspend: Suspend,
    ) -> bool {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).base.mutex));
        let cache_key = ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend);
        let it = UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::find_mut(
            &raw mut (*this).base.entry_map,
            &raw const cache_key,
        );
        if eq::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
            it,
            UnorderedMapWasmWrapperHandleWeakPtrImportWrapperCacheKey::end_mut(&raw mut (*this).base.entry_map),
        ) {
            return false;
        }
        rt::scoped!(
            shared_ptr<WasmWrapperHandle>,
            handle = weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.arrow()).second)
        );
        if !handle.to_bool() {
            return false;
        }
        WasmWrapperHandle::has_code(handle.arrow())
    }

    pub unsafe fn compile_wrapper(
        ret: *mut pair<WasmCompilationResult, WasmCodeKind>,
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const ImportWrapperCacheKey,
    ) {
        rt::object!(result = WasmCompilationResult::construct());
        let mut code_kind = WasmCodeKind::WasmFunction;
        match (*cache_key).kind {
            ImportCallKind::LinkError
            | ImportCallKind::WasmToWasm
            | ImportCallKind::ReexportedJSFunction
            | ImportCallKind::WasmToJSFastApi => {
                unreachable!();
            }
            ImportCallKind::JSFunction | ImportCallKind::UseCallBuiltin | ImportCallKind::RuntimeTypeError => {
                {
                    rt::temp!(t, WasmCompilationResult);
                    compile_wasm_import_call_wrapper(
                        t.p(),
                        (*cache_key).kind,
                        (*cache_key).sig,
                        (*cache_key).expected_arity,
                        (*cache_key).suspend,
                    );
                    WasmCompilationResult::assign_move(result, t.live());
                }
                code_kind = WasmCodeKind::WasmToJsWrapper;
            }
            ImportCallKind::WasmToCapi => {
                {
                    rt::temp!(t, WasmCompilationResult);
                    compile_wasm_capi_call_wrapper(t.p(), (*cache_key).sig);
                    WasmCompilationResult::assign_move(result, t.live());
                }
                code_kind = WasmCodeKind::WasmToCapiWrapper;
            }
        }
        pair::<WasmCompilationResult, WasmCodeKind>::construct_with_u1_move(ret, result, &raw mut code_kind);
    }

    pub unsafe fn compile_wasm_js_fast_call_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        sig: *const CanonicalSig,
    ) -> shared_ptr<WasmWrapperHandle> {
        // Note: the wrapper we're about to compile is specific to this
        // instantiation, so it cannot be shared.
        rt::object!(WasmCompilationResult, result = compile_wasm_js_fast_call_wrapper(sig, callable));
        let mut wrapper_handle = make_shared_0_2::<usize, usize, WasmWrapperHandle, *const usize, usize>(
            NULL_ADDRESS,
            CanonicalSig::signature_hash(sig),
        );
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            rt::scoped!(
                ModificationScope<ImportWrapperCacheKey>,
                cache_scope = <ModificationScope<ImportWrapperCacheKey>>::new(
                    this as *mut WasmWrapperCache<ImportWrapperCacheKey>
                )
            );
            {
                rt::temp!(t, WasmCompilationResult);
                WasmCompilationResult::construct_move(t.p(), result);
                <ModificationScope<ImportWrapperCacheKey>>::add_wrapper(
                    &raw mut cache_scope,
                    t.live(),
                    WasmCodeKind::WasmToJsWrapper,
                    CanonicalSig::signature_hash(sig),
                    <shared_ptr<WasmWrapperHandle>>::new_copy(wrapper_handle),
                )
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::maybe_print(wasm_code);
        StatsCounter::increment(
            Counters::wasm_generated_code_size(Isolate::counters(isolate)),
            WasmCode::instructions(wasm_code).length(),
        );
        StatsCounter::increment(
            Counters::wasm_reloc_size(Isolate::counters(isolate)),
            WasmCode::reloc_info(wasm_code).length(),
        );
        if WasmEngine::log_wrapper_code(get_wasm_engine(), wasm_code) {
            // Log the code immediately in the current isolate.
            WasmEngine::log_outstanding_codes_for_isolate(get_wasm_engine(), isolate);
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
