// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-stack-wrapper-cache.cc, src/wasm/wasm-stack-wrapper-cache.h

use std::ptr;
use crate::lib::utility::pair;
use crate::src::base::hashing::COLLIDING_HASH;
use crate::src::compiler::wasm_compiler::compile_wasm_stack_entry_wrapper;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_wrapper_cache::WasmWrapperCache;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKey {
    pub sig: Ptr<CanonicalSig>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackEntryWrapperCacheKeyHash {
    pub _empty: u8,
}

impl StackEntryWrapperCacheKeyHash {
    #[inline]
    pub unsafe fn call(self, key: Ptr<StackEntryWrapperCacheKey>) -> usize {
        if V8_FLAGS.hashes_collide.to_value() {
            return COLLIDING_HASH as usize;
        }
        key.sig.index().index as usize
    }
}

impl StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn new(sig: Ptr<CanonicalSig>) -> Self { Self { sig } }

    #[inline]
    pub unsafe fn eq(self, rhs: Self) -> bool { self.sig == rhs.sig }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmStackEntryWrapperCache {
    pub base: WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>,
}

rt::derives!(WasmStackEntryWrapperCache, base: WasmWrapperCache<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>);

impl WasmStackEntryWrapperCache {
    #[inline]
    pub unsafe fn construct(&self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WASM_STACK_ENTRY_WRAPPER_CACHE_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WasmWrapperCache::<StackEntryWrapperCacheKey, StackEntryWrapperCacheKeyHash>::destroy(self);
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
        slots: WasmStackEntryWrapperCacheVtable {
            compile_wrapper: |p0, p1, p2, p3| unsafe {
                (*p1).compile_wrapper(Ptr::new(p0), Ptr::new(p2), Ptr::new(p3))
            },
        },
    },));

impl WasmStackEntryWrapperCache {
    pub unsafe fn compile_wrapper(
        &self,
        ret: Ptr<pair<WasmCompilationResult, WasmCodeKind>>,
        isolate: Ptr<Isolate>,
        cache_key: Ptr<StackEntryWrapperCacheKey>,
    ) {
        rt::object!(WasmCompilationResult, result = compile_wasm_stack_entry_wrapper(cache_key.sig));
        ret.construct_with_u1(result, Ptr::to(&mut WasmCodeKind::WasmStackEntryWrapper));
    }
}
