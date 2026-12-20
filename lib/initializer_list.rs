// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::lib::array::array;
use crate::lib::span::span;
use crate::lib::utility::pair;
#[cfg(feature = "testing")]
use crate::lib::variant::UnionWasmValuePrintSymbol;
#[cfg(feature = "testing")]
use crate::test_::common::wasm::fuzzer_common::PrintSymbol;
#[cfg(feature = "unittests")]
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::variant::{__traits_2, variant_2};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::wasm::wasm_value::WasmValue;

impl<_Ep: Copy> initializer_list<_Ep> {
    // The list of the elements of an array.
    #[inline(always)]
    pub const fn of<const LEN: usize>(all: *const [_Ep; LEN]) -> Self {
        Self { __begin: all as *const _Ep, __size: LEN }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { __begin: std::ptr::null::<_Ep>(), __size: 0 } }

    #[inline]
    pub unsafe fn size(self) -> usize { self.__size }

    #[inline]
    pub unsafe fn begin(self) -> *const _Ep { self.__begin }

    #[inline]
    pub unsafe fn end(self) -> *const _Ep { self.__begin.add(self.__size) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list<_Ep> {
    pub __begin: *const _Ep,
    pub __size: usize,
}

#[cfg(feature = "unittests")]
pub type InitializerListShuffleKey = initializer_list<pair<ShuffleKey, array<i8, 16>>>;

pub type InitializerListU8 = initializer_list<pair<span<u8, *const u8>, rt::MemberFn>>;

#[cfg(feature = "testing")]
pub type InitializerListWasmValue =
    initializer_list<variant_2<__traits_2<WasmValue, PrintSymbol>, UnionWasmValuePrintSymbol>>;
