// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-import-wrapper-cache.cc, src/wasm/wasm-import-wrapper-cache.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kNullAddress;
use crate::lib::__atomic::atomic::{__Cr_atomic_d8969, __atomic_base_WasmCode_ptr_0};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__memory::shared_ptr::{make_shared_usize_ref, shared_ptr, weak_ptr};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_a457};
use crate::src::base::hashing::kCollidingHash;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::builtins::builtins::Builtins;
use crate::src::compiler::wasm_compiler::{
    CompileWasmCapiCallWrapper, CompileWasmImportCallWrapper, CompileWasmJSFastCallWrapper,
};
use crate::src::copies::base::hashing::hash_combine_u8_CanonicalTypeIndex_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::js_objects::JSReceiver;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend, import_call_kind};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCode_Kind};
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_objects::UseGenericWasmToJSWrapper;
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_wrapper_cache::{WasmWrapperCache, WasmWrapperCache_ModificationScope, WasmWrapperHandle};

impl WasmWrapperHandle {
    pub unsafe fn ctor_WasmCode_ptr(this: *mut Self, code: *mut WasmCode, addr: usize, signature_hash: usize) {
        (*this).code_pointer_ = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            addr,
            signature_hash,
        );
        (*this).code_ = __Cr_atomic_d8969::<*mut WasmCode>::new_T(code);
        if !code.is_null() {
            WasmCode::IncRef(code);
        }
    }

    pub unsafe fn ctor(this: *mut Self, addr: usize, signature_hash: usize) {
        (*this).code_pointer_ = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            addr,
            signature_hash,
        );
        (*this).code_ = __Cr_atomic_d8969::<*mut WasmCode>::new_T(std::ptr::null_mut::<WasmCode>());
    }

    pub unsafe fn dtor(this: *mut Self) {
        let wasm_code = __atomic_base_WasmCode_ptr_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).code_.base,
            memory_order_acquire,
        );
        if !wasm_code.is_null() {
            WasmCode::DecRef(wasm_code);
        }
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), (*this).code_pointer_);
    }
}

impl WasmImportWrapperCache {
    pub unsafe fn BuiltinForWrapper(this: *mut Self, key: *const ImportWrapperCacheKey) -> __Cr_optional_15d95<i32> {
        if (*key).kind != import_call_kind::kJSFunction {
            return __Cr_optional_15d95::<i32>::__Cr_new_fc009();
        }
        if !IsJSCompatibleSignature((*key).sig) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(builtin::WasmToJsWrapperInvalidSig);
        }
        if UseGenericWasmToJSWrapper((*key).kind, (*key).sig, (*key).suspend) {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(builtin::WasmToJsWrapperAsm);
        }
        __Cr_optional_15d95::<i32>::__Cr_new_fc009()
    }

    pub unsafe fn Get(
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const ImportWrapperCacheKey,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        {
            let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).base.mutex_));
            // If we have an entry already, just return that.
            let it = unordered_map_a457::find_ImportWrapperCacheKey_ref(&raw mut (*this).base.entry_map_, cache_key);
            if !__Cr_op_eq_T_T_95895::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
                it,
                unordered_map_a457::end(&raw mut (*this).base.entry_map_),
            ) {
                let mut handle = weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second);
                let _handle = rt::guard(&raw mut handle);
                if handle.__Cr_to_bool_const_8afed() {
                    core::mem::forget(_handle);
                    return handle;
                }
            }
            // Check if we should use a builtin.
            let mut builtin = Self::BuiltinForWrapper(this, cache_key);
            if builtin.__Cr_to_bool_const_b2e93() {
                let call_target =
                    Builtins::EmbeddedEntryOf(*__Cr_optional_15d95::<i32>::__Cr_op_deref_67575(&raw mut builtin));
                let mut wrapper_handle =
                    make_shared_usize_ref(call_target, CanonicalSig::signature_hash((*cache_key).sig));
                let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
                weak_ptr::<WasmWrapperHandle>::op_assign_1228(
                    unordered_map_a457::op_index_ImportWrapperCacheKey_ref(&raw mut (*this).base.entry_map_, cache_key),
                    wrapper_handle,
                );
                core::mem::forget(_wrapper_handle);
                return wrapper_handle;
            }
        }
        // Fall back to compile a new wrapper.
        rt::local!(parts, pair<WasmCompilationResult, WasmCode_Kind>);
        Self::CompileWrapper(parts, this, isolate, cache_key);
        let unused_ = rt::guard(parts);
        let result = __Cr_get_T_610_8d36b::<WasmCompilationResult, WasmCode_Kind>(parts);
        let code_kind = __Cr_get_T_610_04e97::<WasmCompilationResult, WasmCode_Kind>(parts);
        {
            rt::temp!(t_1, WasmCompilationResult);
            WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
            WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::CacheCompiledWrapper(
                this as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
                isolate,
                t_1.live(),
                *code_kind,
                *cache_key,
                shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_mutrtcvoid_870db(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            )
        }
    }

    pub unsafe fn HasCodeForTesting(
        this: *mut Self,
        kind: ImportCallKind,
        sig: *const CanonicalSig,
        expected_arity: i32,
        suspend: Suspend,
    ) -> bool {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).base.mutex_));
        let cache_key = ImportWrapperCacheKey::new(kind, sig, expected_arity, suspend);
        let it =
            unordered_map_a457::find_ImportWrapperCacheKey_ref(&raw mut (*this).base.entry_map_, &raw const cache_key);
        if __Cr_op_eq_T_T_95895::<ImportWrapperCacheKey, weak_ptr<WasmWrapperHandle>>(
            it,
            unordered_map_a457::end(&raw mut (*this).base.entry_map_),
        ) {
            return false;
        }
        let mut handle = weak_ptr::<WasmWrapperHandle>::lock(&raw const (*it.op_arrow()).second);
        let _handle = rt::guard(&raw mut handle);
        if !handle.__Cr_to_bool_const_8afed() {
            return false;
        }
        WasmWrapperHandle::has_code(handle.op_arrow())
    }

    pub unsafe fn CompileWrapper(
        ret: *mut pair<WasmCompilationResult, WasmCode_Kind>,
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const ImportWrapperCacheKey,
    ) {
        rt::local!(result, WasmCompilationResult);
        WasmCompilationResult::ctor(result);
        let _result = rt::guard(result);
        let mut code_kind: WasmCode_Kind = 0;
        match (*cache_key).kind {
            import_call_kind::kLinkError
            | import_call_kind::kWasmToWasm
            | import_call_kind::kReexportedJSFunction
            | import_call_kind::kWasmToJSFastApi => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            import_call_kind::kJSFunction | import_call_kind::kUseCallBuiltin | import_call_kind::kRuntimeTypeError => {
                {
                    rt::temp!(t_1, WasmCompilationResult);
                    CompileWasmImportCallWrapper(
                        t_1.p(),
                        (*cache_key).kind,
                        (*cache_key).sig,
                        (*cache_key).expected_arity,
                        (*cache_key).suspend,
                    );
                    WasmCompilationResult::op_assign(result, t_1.live());
                }
                code_kind = WasmCode::kWasmToJsWrapper;
            }
            import_call_kind::kWasmToCapi => {
                {
                    rt::temp!(t_2, WasmCompilationResult);
                    CompileWasmCapiCallWrapper(t_2.p(), (*cache_key).sig);
                    WasmCompilationResult::op_assign(result, t_2.live());
                }
                code_kind = WasmCode::kWasmToCapiWrapper;
            }
            _ => {}
        }
        pair::<WasmCompilationResult, WasmCode_Kind>::ctor_WasmCompilationResult_ref(ret, result, &raw mut code_kind);
    }

    pub unsafe fn CompileWasmJsFastCallWrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        callable: DirectHandle<JSReceiver>,
        sig: *const CanonicalSig,
    ) -> shared_ptr<WasmWrapperHandle, *mut WasmWrapperHandle> {
        // Note: the wrapper we're about to compile is specific to this
        // instantiation, so it cannot be shared.
        rt::local!(result, WasmCompilationResult);
        CompileWasmJSFastCallWrapper(result, sig, callable);
        let _result = rt::guard(result);
        let mut wrapper_handle = make_shared_usize_ref(kNullAddress, CanonicalSig::signature_hash(sig));
        let _wrapper_handle = rt::guard(&raw mut wrapper_handle);
        let wasm_code: *mut WasmCode = {
            let mut cache_scope =
                WasmWrapperCache_ModificationScope::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::new(
                    this as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
                );
            let _cache_scope = rt::guard(&raw mut cache_scope);
            {
                rt::temp!(t_1, WasmCompilationResult);
                WasmCompilationResult::ctor_WasmCompilationResult_ref(t_1.p(), result);
                WasmWrapperCache_ModificationScope::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::AddWrapper(
                    &raw mut cache_scope,
                    t_1.live(),
                    WasmCode::kWasmToJsWrapper,
                    CanonicalSig::signature_hash(sig),
                    shared_ptr::<WasmWrapperHandle, *mut WasmWrapperHandle>::__Cr_new_T_d58d3(wrapper_handle),
                )
            }
        };
        // To avoid lock order inversion, code printing must happen after the
        // end of the {cache_scope}.
        WasmCode::MaybePrint(wasm_code);
        StatsCounter::Increment(
            Counters::wasm_generated_code_size(Isolate::counters(isolate)),
            WasmCode::instructions(wasm_code).length(),
        );
        StatsCounter::Increment(
            Counters::wasm_reloc_size(Isolate::counters(isolate)),
            WasmCode::reloc_info(wasm_code).length(),
        );
        if WasmEngine::LogWrapperCode(GetWasmEngine(), wasm_code) {
            // Log the code immediately in the current isolate.
            WasmEngine::LogOutstandingCodesForIsolate(GetWasmEngine(), isolate);
        }
        core::mem::forget(_wrapper_handle);
        wrapper_handle
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWrapperCacheKey {
    pub kind: ImportCallKind,
    pub sig: *const CanonicalSig,
    pub expected_arity: i32,
    pub suspend: Suspend,
}

impl ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn new(kind: ImportCallKind, sig: *const CanonicalSig, expected_arity: i32, suspend: Suspend) -> Self {
        Self { kind, sig, expected_arity, suspend }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, rhs: *const Self) -> bool {
        (*this).kind == (*rhs).kind
            && ((*this).sig == (*rhs).sig
                && ((*this).expected_arity == (*rhs).expected_arity && (*this).suspend == (*rhs).suspend))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWrapperCacheKey_Hash {
    pub _empty: u8,
}

impl ImportWrapperCacheKey_Hash {
    #[inline]
    pub unsafe fn call(self, key: *const ImportWrapperCacheKey) -> usize {
        if (*v8_flags.p()).hashes_collide.to_bool() {
            return kCollidingHash as usize;
        }
        hash_combine_u8_CanonicalTypeIndex_i32((*key).kind, CanonicalSig::index((*key).sig), (*key).expected_arity)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCache_vtable {
    pub CompileWrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCode_Kind>,
        *mut WasmImportWrapperCache,
        *mut Isolate,
        *const ImportWrapperCacheKey,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmImportWrapperCache {
    pub base: WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
}

pub static WasmImportWrapperCache_VTABLE: rt::Const<(rt::VTable<WasmImportWrapperCache_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmImportWrapperCache_vtable { CompileWrapper: WasmImportWrapperCache::CompileWrapper },
    },));

impl WasmImportWrapperCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::wasm_ctor_a62c3(
            this as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
        );
        (*this).base.vptr = &raw const WasmImportWrapperCache_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmWrapperCache::<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>::wasm_dtor_40a5d(
            this as *mut WasmWrapperCache<ImportWrapperCacheKey, ImportWrapperCacheKey_Hash>,
        );
    }
}
