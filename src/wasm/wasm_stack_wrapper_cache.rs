// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-stack-wrapper-cache.cc, src/wasm/wasm-stack-wrapper-cache.h

use std::ptr;
use crate::lib::utility::pair;
use crate::src::base::flags::Eq;
use crate::src::base::hashing::COLLIDING_HASH;
use crate::src::compiler::wasm_compiler::compile_wasm_stack_entry_wrapper;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKey {
    pub sig: *const CanonicalSig,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKeyHash {
    pub _empty: u8,
}

impl StackEntryWrapperCacheKeyHash {
    #[inline]
    pub unsafe fn call(self, key: *const StackEntryWrapperCacheKey) -> usize {
        if V8_FLAGS.hashes_collide.to_value() {
            return COLLIDING_HASH as usize;
        }
        CanonicalSig::index((*key).sig).base.index as usize
    }
}

impl StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn new(sig: *const CanonicalSig) -> Self { Self { sig } }

    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool { self.sig == rhs.sig }
}

rt::forward!(StackEntryWrapperCacheKey as Eq<StackEntryWrapperCacheKey>: eq(this: Self, rhs: Self) -> bool = Self::eq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryWrapperCache {
    pub base: WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
}

impl WasmStackEntryWrapperCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::construct(
            this as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
        );
        (*this).base.vptr = rt::table!(WASM_STACK_ENTRY_WRAPPER_CACHE_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::destroy(
            this as *mut WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryWrapperCacheVtable {
    pub compile_wrapper: unsafe fn(
        *mut pair<WasmCompilationResult, WasmCodeKind>,
        *mut WasmStackEntryWrapperCache,
        *mut Isolate,
        *const StackEntryWrapperCacheKey,
    ),
}

pub static WASM_STACK_ENTRY_WRAPPER_CACHE_VTABLE: rt::Const<(rt::VTable<WasmStackEntryWrapperCacheVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmStackEntryWrapperCacheVtable { compile_wrapper: WasmStackEntryWrapperCache::compile_wrapper },
    },));

impl WasmStackEntryWrapperCache {
    pub unsafe fn compile_wrapper(
        ret: *mut pair<WasmCompilationResult, WasmCodeKind>,
        this: *mut Self,
        isolate: *mut Isolate,
        cache_key: *const StackEntryWrapperCacheKey,
    ) {
        rt::object!(WasmCompilationResult, result = compile_wasm_stack_entry_wrapper((*cache_key).sig));
        pair::construct_with_u1_move(ret, result, &mut WasmCodeKind::WasmStackEntryWrapper);
    }
}
