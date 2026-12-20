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

use crate::lib::__functional::hash::__Cr___hash_impl_f4add;
use crate::lib::__hash_table::{__hash_table_495f, __hash_table_9931, __hash_table_bcf4};
use crate::lib::__utility::pair::pair_a054;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, __Cr_forward_as_tuple_T_1154_70407, forward_as_tuple};
use crate::lib::unordered_map::{
    __unordered_map_hasher_WasmOpcode_dee7, unordered_map_WasmOpcode_Entry, unordered_map_string_TestSuite_ptr,
    unordered_map_usize_CallReaction,
};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::CallReaction;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl __unordered_map_hasher_WasmOpcode_dee7 {
    #[inline]
    pub unsafe fn call_WasmOpcode_ref(self, __x: WasmOpcode) -> usize {
        __Cr___hash_impl_f4add::<u32> { _empty: 0, _of: std::marker::PhantomData }.__Cr_call_T_const_d430f(__x)
    }
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn emplace_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *const basic_string<i8>,
        __args_2: *const *mut TestSuite,
    ) -> pair_a054 {
        pair_a054::__Cr_new_T_185_9f4a5(__hash_table_9931::__emplace_unique_string_ref_TestSuite_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_CallReaction {
    pub unsafe fn __Cr_op_index_usize_ref_5b8f3(this: *mut Self, __k: *const usize) -> *mut CallReaction {
        &raw mut (*__hash_table_495f::__emplace_unique_03e4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn __Cr_op_index_usize_ref_b5667(this: *mut Self, __k: *mut usize) -> *mut CallReaction {
        &raw mut (*__hash_table_495f::__emplace_unique_d094(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_70407::<*mut usize>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_WasmOpcode_Entry {
    pub unsafe fn op_index_WasmOpcode_ref(this: *mut Self, __k: *const WasmOpcode) -> *mut InstructionStatistics_Entry {
        &raw mut (*__hash_table_bcf4::__emplace_unique_69ec(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const WasmOpcode>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
