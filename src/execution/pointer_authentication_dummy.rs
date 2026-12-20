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
    #[inline(always)]
    pub unsafe fn AuthenticatePC(pc_address: *mut usize, p2: u32) -> usize { *pc_address }

    #[inline(always)]
    pub unsafe fn StripPAC(pc: usize) -> usize { pc }

    #[inline(always)]
    pub unsafe fn ReplacePC(pc_address: *mut usize, new_pc: usize, p3: i32, p4: i32) { *pc_address = new_pc; }

    #[inline(always)]
    pub unsafe fn SignAndCheckPC(p1: *mut Isolate, pc: usize, p3: usize) -> usize { pc }

    #[inline(always)]
    pub unsafe fn MoveSignedPC(p1: *mut Isolate, pc: usize, p3: usize, p4: usize) -> usize {
        rt::check!(
            (*v8_flags.p()).wasm_deopt.to_bool() || (*v8_flags.p()).wasm_growable_stacks.to_bool(),
            V8_Fatal,
            c"v8_flags.wasm_deopt || v8_flags.wasm_growable_stacks"
        );
        pc
    }
}
