// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/pointer-authentication-dummy.h

use crate::src::base::logging::check;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::pointer_authentication::PointerAuthentication;
use crate::src::flags::flags::V8_FLAGS;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn authenticate_pc(pc_address: Ptr<usize>, p2: u32) -> usize { *pc_address }

    /// When CFI is enabled, authenticate the address stored in {pc_address} and
    /// replace it with {new_pc}, after signing it. {offset_from_sp} is the offset
    /// between {pc_address} and the pointer used as a context for signing.
    /// When CFI is not enabled, store {new_pc} to {pc_address} without signing.
    /// Store {new_pc} to {pc_address} without signing.
    #[inline(always)]
    pub unsafe fn replace_pc(pc_address: Ptr<usize>, new_pc: usize, p3: i32) { *pc_address.m() = new_pc; }

    /// When CFI is enabled, sign {pc} using {sp}, check the address and return the
    /// signed value. When CFI is not enabled, return {pc} unmodified. This method
    /// only applies in the deoptimizer.
    /// Return {pc} unmodified.
    #[inline(always)]
    pub unsafe fn sign_and_check_pc(p1: Ptr<Isolate>, pc: usize, p3: usize) -> usize { pc }

    /// When CFI is enabled, verify that {pc} is signed correctly for {old_sp},
    /// then re-sign {pc} using {new_sp} and return the signed value. When CFI is
    /// not enabled, return {pc} unmodified. This method only applies in the
    /// deoptimizer for wasm deoptimizations.
    #[inline(always)]
    pub unsafe fn move_signed_pc(p1: Ptr<Isolate>, pc: usize, p3: usize, p4: usize) -> usize {
        // Only used by wasm deoptimizations and growable stacks.
        check!(
            V8_FLAGS.wasm_deopt.to_value() || V8_FLAGS.wasm_growable_stacks.to_value(),
            c"v8_flags.wasm_deopt || v8_flags.wasm_growable_stacks"
        );
        pc
    }
}
