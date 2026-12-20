//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/hash.h

use crate::src::copies::lib::__functional::hash::{__hash_impl_u32, hash_u32};
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_impl_WasmOpcode {
    pub _empty: u8,
}

impl __hash_impl_WasmOpcode {
    #[inline]
    pub unsafe fn call(self, __v: WasmOpcode) -> usize {
        (*(&mut rt::zeroed!(hash_u32) as *mut hash_u32 as *const __hash_impl_u32)).call(__v)
    }
}
