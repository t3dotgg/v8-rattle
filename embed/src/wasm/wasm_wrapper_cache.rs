// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-wrapper-cache-inl.h, src/wasm/wasm-wrapper-cache.cc, src/wasm/wasm-wrapper-cache.h
// What libv8.so has in another form than src/wasm/wasm_wrapper_cache.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperHandle {
    pub code_pointer: WasmCodePointer,
    pub code: AtomicPtr<Ptr<WasmCode>, __cxx_atomic_base_impl<Ptr<WasmCode>>>,
}
