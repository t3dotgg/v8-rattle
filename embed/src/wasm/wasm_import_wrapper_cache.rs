// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-import-wrapper-cache.cc, src/wasm/wasm-import-wrapper-cache.h
// What libv8.so has in another form than src/wasm/wasm_import_wrapper_cache.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

impl WasmWrapperHandle {
    pub unsafe fn construct(&self, addr: usize, signature_hash: usize) {
        self.m().code_pointer =
            get_process_wide_wasm_code_pointer_table().allocate_and_initialize_entry(addr, signature_hash);
        self.m().code = AtomicPtr::<Ptr<WasmCode>, __cxx_atomic_base_impl<Ptr<WasmCode>>>::from_value(Ptr::null());
    }
}
