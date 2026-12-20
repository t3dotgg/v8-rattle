// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::functional::__hash_impl_2;
use crate::lib::hash_table::HashTableInstructionStatisticsEntry;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_1};
use crate::lib::unordered_map::{UnorderedMapHasherInstructionStatisticsEntry, UnorderedMapInstructionStatisticsEntry};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::tools::wasm::module_inspector::InstructionStatisticsEntry;

impl UnorderedMapHasherInstructionStatisticsEntry {
    #[inline]
    pub unsafe fn call_wasm_opcode(self, __x: pair<WasmOpcode, InstructionStatisticsEntry>) -> usize {
        __hash_impl_2::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(__x.first)
    }

    #[inline]
    pub unsafe fn call_x_wasm_opcode(self, __x: WasmOpcode) -> usize {
        __hash_impl_2::<u32> { _empty: 0, _of: std::marker::PhantomData }.call(__x)
    }
}

impl UnorderedMapInstructionStatisticsEntry {
    pub unsafe fn index_copy_wasm_opcode(this: *mut Self, __k: *const WasmOpcode) -> *mut InstructionStatisticsEntry {
        &raw mut (*HashTableInstructionStatisticsEntry::__emplace_unique_wasm_opcode(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_9::<*const WasmOpcode, tuple_1<*const u32>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}
