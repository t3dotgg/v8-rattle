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

use crate::lib::__functional::hash::__hash_impl_usize;
use crate::lib::__functional::operations::{equal_to_string, equal_to_usize};
use crate::lib::__hash_table::__hash_table_9907;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::forward_as_tuple;
use crate::lib::unordered_map::{
    __unordered_map_equal_string_e87e, __unordered_map_hasher_string_3c4e, unordered_map_string_usize,
};
use crate::src::copies::lib::tuple::{__Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e, forward_as_tuple_usize};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__functional::hash::__hash_impl_WasmOpcode;
use crate::test_::common::copies::lib::__functional::operations::equal_to_WasmOpcode;
use crate::test_::common::copies::lib::__hash_table::{
    __hash_iterator_56b9, __hash_iterator_59ea, __hash_table_495f, __hash_table_9931, __hash_table_bcf4,
    op_eq___hash_iterator_59ea_ref,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::pointer_traits_24e4;
use crate::test_::common::copies::lib::__utility::pair::{
    pair_a054, pair_const_WasmOpcode_Entry, pair_const_string_TestSuite_ptr, pair_const_usize_CallReaction,
};
use crate::test_::common::copies::lib::tuple::forward_as_tuple_WasmOpcode_ref;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::CallReaction;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_3dee {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_dac9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_WasmOpcode_dee7 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_3dee {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_3c4e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_dac9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_WasmOpcode_dee7 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_3dee {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_usize_dac9 {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_WasmOpcode_dee7 {
    #[inline]
    pub unsafe fn call(mut self, __x: WasmOpcode) -> usize {
        (*(&raw mut self as *const __hash_impl_WasmOpcode)).call(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_3159 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_9a7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_WasmOpcode_6b85 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_3159 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_e87e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_9a7e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_WasmOpcode_6b85 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_3159 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_TestSuite_ptr, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_9a7e {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_usize_CallReaction, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

impl __unordered_map_equal_WasmOpcode_6b85 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_WasmOpcode_Entry, __y: WasmOpcode) -> bool {
        (*(&raw mut self as *const equal_to_WasmOpcode)).call(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_e161 {
    pub __i_: __hash_iterator_56b9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_fa01 {
    pub __i_: __hash_iterator_59ea,
}

impl __hash_map_iterator_e161 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_56b9) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_fa01 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_59ea) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_WasmOpcode_Entry { self.__i_.op_deref() }
}

impl __hash_map_iterator_e161 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_TestSuite_ptr {
        pointer_traits_24e4::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_fa01 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_59ea::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_e161, __y: __hash_map_iterator_e161) -> bool {
    crate::test_::common::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_fa01_ref(__x: __hash_map_iterator_fa01, __y: __hash_map_iterator_fa01) -> bool {
    op_eq___hash_iterator_59ea_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_TestSuite_ptr {
    pub __table_: __hash_table_9931,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_CallReaction {
    pub __table_: __hash_table_495f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_WasmOpcode_Entry {
    pub __table_: __hash_table_bcf4,
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9931::new() } }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9907::new() } }
}

impl unordered_map_usize_CallReaction {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_495f::new() } }
}

impl unordered_map_WasmOpcode_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_bcf4::new() } }
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9931::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_ced6f(this: *mut Self) { __hash_table_9907::__Cr_dtor_f5991(&raw mut (*this).__table_); }
}

impl unordered_map_WasmOpcode_Entry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_bcf4::dtor(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_bcf4::size_const(&raw const (*this).__table_) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_fa01 {
        __hash_map_iterator_fa01::new(__hash_table_bcf4::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_e161 {
        __hash_map_iterator_e161::new(__hash_table_9931::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_WasmOpcode_Entry {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_fa01 {
        __hash_map_iterator_fa01::new(__hash_table_bcf4::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn emplace_string_ref_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *const string,
        __args_2: *const *mut TestSuite,
    ) -> pair_a054 {
        pair_a054::new_587f(__hash_table_9931::__emplace_unique_string_ref_TestSuite_ptr_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_usize_CallReaction {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const usize) -> usize {
        __hash_table_495f::__erase_unique_usize(&raw mut (*this).__table_, __k)
    }
}

impl unordered_map_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_e161 {
        __hash_map_iterator_e161::new(__hash_table_9931::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_CallReaction {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const usize) -> usize {
        __hash_table_495f::__count_unique_usize(&raw const (*this).__table_, __k)
    }

    pub unsafe fn __Cr_op_index_usize_ref_5b8f3(this: *mut Self, __k: *const usize) -> *mut CallReaction {
        &raw mut (*__hash_table_495f::__emplace_unique_03e4(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_usize_ref_usize_ref_1154_19b4e(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_WasmOpcode_Entry {
    pub unsafe fn op_index(this: *mut Self, __k: *const WasmOpcode) -> *mut InstructionStatistics_Entry {
        &raw mut (*__hash_table_bcf4::__emplace_unique_69ec(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_WasmOpcode_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_usize_CallReaction {
    pub unsafe fn __Cr_op_index_usize_ref_b5667(this: *mut Self, __k: *mut usize) -> *mut CallReaction {
        &raw mut (*__hash_table_495f::__emplace_unique_d094(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_usize(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
