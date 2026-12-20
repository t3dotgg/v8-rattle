// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime.cc, src/runtime/runtime.h
// What libv8.so has in another form than src/runtime/runtime.rs, or alone.

use super::*;

pub unsafe extern "C" fn initialize_intrinsic_function_names_c() { initialize_intrinsic_function_names() }

impl Runtime {
    /// Get the intrinsic function with the given name.
    pub unsafe fn function_for_name(name: *const u8, length: i32) -> *const RuntimeFunction {
        call_once_u8(INITIALIZE_FUNCTION_NAME_MAP_ONCE.p(), Some(initialize_intrinsic_function_names_c));
        let mut identifier = IntrinsicFunctionIdentifier::new(name, length);
        let entry = TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy::lookup(
            *RUNTIME_FUNCTION_NAME_MAP.p()
                as *const TemplateHashMapImplVoidHashEqualityThenKeyMatcherDefaultAllocationPolicy,
            &(&raw mut identifier as *mut rt::c_void),
            IntrinsicFunctionIdentifier::hash(&raw mut identifier),
        );
        if !entry.is_null() {
            return (*entry).value as *const RuntimeFunction;
        }
        std::ptr::null::<RuntimeFunction>()
    }
}
