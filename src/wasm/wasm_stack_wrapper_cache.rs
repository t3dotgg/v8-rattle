// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-stack-wrapper-cache.cc, src/wasm/wasm-stack-wrapper-cache.h

use crate::lib::__utility::pair::pair;
use crate::src::base::hashing::kCollidingHash;
use crate::src::compiler::wasm_compiler::CompileWasmStackEntryWrapper;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::{WasmCode, WasmCode_Kind};
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

impl WasmStackEntryWrapperCache {
    pub unsafe fn CompileWrapper(
        ret: *mut pair<WasmCompilationResult, WasmCode_Kind>,
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const StackEntryWrapperCacheKey,
    ) {
        rt::local!(result, WasmCompilationResult);
        CompileWasmStackEntryWrapper(result, (*cache_key).sig);
        let _result = rt::guard(result);
        pair::<WasmCompilationResult, WasmCode_Kind>::ctor_WasmCompilationResult_ref(
            ret,
            result,
            &mut WasmCode::kWasmStackEntryWrapper,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKey {
    pub sig: *const CanonicalSig,
}

impl StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn new(sig: *const CanonicalSig) -> Self { Self { sig } }

    #[inline]
    pub unsafe fn op_eq(self, rhs: Self) -> bool { self.sig == rhs.sig }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKey_Hash {
    pub _empty: u8,
}

impl StackEntryWrapperCacheKey_Hash {
    #[inline]
    pub unsafe fn call(self, key: *const StackEntryWrapperCacheKey) -> usize {
        if (*v8_flags.p()).hashes_collide.to_bool() {
            return kCollidingHash as usize;
        }
        CanonicalSig::index((*key).sig).base.index as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryWrapperCache_vtable {
    pub CompileWrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCode_Kind>,
        *mut WasmStackEntryWrapperCache,
        *mut Isolate,
        *const StackEntryWrapperCacheKey,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryWrapperCache {
    pub base: WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
}

pub static WasmStackEntryWrapperCache_VTABLE: rt::Const<(rt::VTable<WasmStackEntryWrapperCache_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmStackEntryWrapperCache_vtable { CompileWrapper: WasmStackEntryWrapperCache::CompileWrapper },
    },));

impl WasmStackEntryWrapperCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::wasm_ctor_63171(
            this as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
        );
        (*this).base.vptr = &raw const WasmStackEntryWrapperCache_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>::wasm_dtor_db839(
            this as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKey_Hash>,
        );
    }
}
