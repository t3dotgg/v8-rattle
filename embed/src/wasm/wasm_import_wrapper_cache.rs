// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-import-wrapper-cache.cc, src/wasm/wasm-import-wrapper-cache.h
// What libv8.so has in another form than src/wasm/wasm_import_wrapper_cache.rs, or alone.

use super::*;

impl WasmWrapperHandle {
    pub unsafe fn construct_with_code(this: *mut Self, code: *mut WasmCode, addr: usize, signature_hash: usize) {
        (*this).code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            addr,
            signature_hash,
        );
        (*this).code = AtomicPtr::<*mut WasmCode, __cxx_atomic_base_impl<*mut WasmCode>>::from_d(code);
        if !code.is_null() {
            WasmCode::inc_ref(code);
        }
    }

    pub unsafe fn construct(this: *mut Self, addr: usize, signature_hash: usize) {
        (*this).code_pointer = WasmCodePointerTable::allocate_and_initialize_entry(
            get_process_wide_wasm_code_pointer_table(),
            addr,
            signature_hash,
        );
        (*this).code =
            AtomicPtr::<*mut WasmCode, __cxx_atomic_base_impl<*mut WasmCode>>::from_d(std::ptr::null_mut::<WasmCode>());
    }
}
