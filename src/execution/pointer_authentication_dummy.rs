// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/pointer-authentication-dummy.h

use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::flags::flags::v8_flags;

impl PointerAuthentication {
    // Dummy implementation of the PointerAuthentication class methods, to be used
    // when CFI is not enabled.

    /// When CFI is enabled, authenticate the address stored in {pc_address} and
    /// return the authenticated address. {offset_from_sp} is the offset between
    /// {pc_address} and the pointer used as a context for signing.
    /// When CFI is not enabled, simply load return address from {pc_address} and
    /// return it.
    /// Load return address from {pc_address} and return it.
    #[inline(always)]
    pub unsafe fn AuthenticatePC(pc_address: *mut usize, p2: u32) -> usize { *pc_address }

    /// When CFI is enabled, authenticate the address stored in {pc_address} and
    /// replace it with {new_pc}, after signing it. {offset_from_sp} is the offset
    /// between {pc_address} and the pointer used as a context for signing.
    /// When CFI is not enabled, store {new_pc} to {pc_address} without signing.
    /// Store {new_pc} to {pc_address} without signing.
    #[inline(always)]
    pub unsafe fn ReplacePC(pc_address: *mut usize, new_pc: usize, p3: i32, p4: i32) { *pc_address = new_pc; }

    /// When CFI is enabled, sign {pc} using {sp}, check the address and return the
    /// signed value. When CFI is not enabled, return {pc} unmodified. This method
    /// only applies in the deoptimizer.
    /// Return {pc} unmodified.
    #[inline(always)]
    pub unsafe fn SignAndCheckPC(p1: *mut Isolate, pc: usize, p3: usize) -> usize { pc }

    /// When CFI is enabled, verify that {pc} is signed correctly for {old_sp},
    /// then re-sign {pc} using {new_sp} and return the signed value. When CFI is
    /// not enabled, return {pc} unmodified. This method only applies in the
    /// deoptimizer for wasm deoptimizations.
    #[inline(always)]
    pub unsafe fn MoveSignedPC(p1: *mut Isolate, pc: usize, p3: usize, p4: usize) -> usize {
        // Only used by wasm deoptimizations and growable stacks.
        rt::check!(
            (*v8_flags.p()).wasm_deopt.to_bool() || (*v8_flags.p()).wasm_growable_stacks.to_bool(),
            V8_Fatal,
            c"v8_flags.wasm_deopt || v8_flags.wasm_growable_stacks"
        );
        pc
    }
}
