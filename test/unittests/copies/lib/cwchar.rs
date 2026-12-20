// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/cwchar

use crate::imports::wmemchr;
use crate::src::wasm::value_type::GenericKind;
use crate::src::wasm::wasm_opcodes::WasmOpcode;

#[inline]
pub unsafe fn __constexpr_wmemchr_const_i32_i32(__str: *const i32, __value: i32, __count: usize) -> *const i32 {
    let value_buffer: i32 = (&raw const __value).read_unaligned();
    wmemchr(__str, value_buffer, __count)
}

#[inline]
pub unsafe fn __constexpr_wmemchr_const_u32_u32(__str: *const u32, mut __value: u32, __count: usize) -> *const u32 {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const u32
}

#[inline]
pub unsafe fn __constexpr_wmemchr_const_GenericKind_GenericKind(
    __str: *const GenericKind,
    mut __value: GenericKind,
    __count: usize,
) -> *const GenericKind {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const GenericKind
}

#[inline]
pub unsafe fn __constexpr_wmemchr_const_WasmOpcode_WasmOpcode(
    __str: *const WasmOpcode,
    mut __value: WasmOpcode,
    __count: usize,
) -> *const WasmOpcode {
    let value_buffer: i32 = (&raw mut __value as *const i32).read_unaligned();
    wmemchr(__str as *const i32, value_buffer, __count) as *const WasmOpcode
}
