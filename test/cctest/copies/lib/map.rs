// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::__tree::__tree_6eee;
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_synth_three_way_comparator_less_string_string,
};
use crate::lib::map::{__map_value_compare_string_5332, map_string_usize};
use crate::lib::string::string;
use crate::src::copies::lib::__memory::pointer_traits::pointer_traits_pair_const_i32_usize_ptr;
use crate::src::copies::lib::__tree::{__tree_203a, __tree_const_iterator_663f, op_eq___tree_iterator_846b_ref};
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_synth_three_way_comparator_less_const_i8_ptr_string, __lazy_synth_three_way_comparator_less_i32_i32,
};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_usize, pair_i32_usize};
use crate::src::copies::lib::map::{__map_iterator_4b37, multimap_usize_CodeEntryMapInfo};
use crate::test_::cctest::cctest::CcTest;
use crate::test_::cctest::copies::lib::__memory::pointer_traits::{
    pointer_traits_8c9e, pointer_traits_ac1f, pointer_traits_c6bc,
};
use crate::test_::cctest::copies::lib::__tree::{
    __tree_0e0f, __tree_4bb4, __tree_5b03, __tree_70e7, __tree_const_iterator_2511, __tree_const_iterator_4338,
    __tree_const_iterator_b076, __tree_const_iterator_b927, __tree_iterator_5673, __tree_iterator_72c6,
    __tree_iterator_7aa8, __tree_iterator_a890, op_eq___tree_const_iterator_4338_ref,
    op_eq___tree_const_iterator_b076_ref, op_eq___tree_const_iterator_b927_ref, op_eq___tree_iterator_a890_ref,
    op_ne___tree_const_iterator_4338_ref, op_ne___tree_const_iterator_b076_ref, op_ne___tree_iterator_a890_ref,
};
use crate::test_::cctest::copies::lib::__utility::pair::{
    __Cr_pair_const_void_ptr_CodeEventEntry_1e306, __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6, pair_3665, pair_7d89,
    pair_7df4, pair_91d8, pair_const_string_CcTest_ptr, pair_const_string_SymbolInfo, pair_fd39,
};
use crate::test_::cctest::copies::lib::__utility::swap::{swap_less_i32, swap_less_string};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolInfo;
use crate::test_::common::copies::lib::__functional::operations::less_const_void_ptr;
use crate::test_::common::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_9e62, __lazy_compare_result_less_f322, __lazy_synth_three_way_comparator_ce5a,
    __lazy_synth_three_way_comparator_less_fafd,
};
use crate::test_::shared::copies::lib::__utility::pair::pair_string_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_void_ptr_ecd6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_const_void_ptr_ea4b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_4b36 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_i32_pair_const_i32_usize_less {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_ed35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_733e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_407b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_7444 {
    pub _empty: u8,
}

impl __map_value_compare_const_void_ptr_ea4b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_pair_const_i32_usize_less {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_733e {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_7444 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_void_ptr_ecd6 {
    #[inline]
    pub unsafe fn new(__c: less_const_void_ptr) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_i32_4b36 {
    #[inline]
    pub unsafe fn new(__c: less_i32) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_ed35 {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_407b {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_const_void_ptr_ecd6 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less_const_void_ptr { this as *const less_const_void_ptr }
}

impl __map_value_compare_const_void_ptr_ea4b {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_pair_const_i32_usize_less {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_733e {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_string_7444 {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

impl __map_value_compare_i32_4b36 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) { swap_less_i32(this as *mut less_i32, __y as *mut less_i32); }
}

impl __map_value_compare_string_5332 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __y: *mut Self) {
        swap_less_string(this as *mut less_string, __y as *mut less_string);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_5bfa {
    pub __comp_: __lazy_synth_three_way_comparator_ce5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_eea0 {
    pub __comp_: __lazy_synth_three_way_comparator_less_fafd,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_8b7d {
    pub __comp_: __lazy_synth_three_way_comparator_less_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_82aa {
    pub __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_aea8 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_7573 {
    pub __comp_: __lazy_synth_three_way_comparator_less_string_string,
}

impl __lazy_synth_three_way_comparator_5bfa {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_void_ptr_ecd6) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_ce5a::new(__map_value_compare_const_void_ptr_ecd6::key_comp(
                __comp,
            )),
        }
    }
}

impl __lazy_synth_three_way_comparator_eea0 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_const_void_ptr_ea4b) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_fafd::new(
                __map_value_compare_const_void_ptr_ea4b::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_8b7d {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_i32_pair_const_i32_usize_less) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_i32_i32::new(
                *__map_value_compare_i32_pair_const_i32_usize_less::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_82aa {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_733e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_const_i8_ptr_string::new(
                *__map_value_compare_string_733e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_aea8 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_733e) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_733e::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_7573 {
    #[inline]
    pub unsafe fn new(__comp: *const __map_value_compare_string_7444) -> Self {
        Self {
            __comp_: __lazy_synth_three_way_comparator_less_string_string::__Cr_new_less_ref_a7066(
                *__map_value_compare_string_7444::key_comp(__comp),
            ),
        }
    }
}

impl __lazy_synth_three_way_comparator_5bfa {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
    ) -> __lazy_compare_result_9e62 {
        __lazy_synth_three_way_comparator_ce5a::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_eea0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const rt::c_void,
        __rhs: *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306,
    ) -> __lazy_compare_result_less_f322 {
        __lazy_synth_three_way_comparator_less_fafd::call(&raw const (*this).__comp_, __lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_8b7d {
    #[inline]
    pub unsafe fn call(this: *const Self, __lhs: i32, __rhs: pair_const_i32_usize) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_i32_i32::call(__lhs, __rhs.first)
    }
}

impl __lazy_synth_three_way_comparator_82aa {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const i8,
        __rhs: *const pair_const_string_CcTest_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_const_i8_ptr_string::call(__lhs, &raw const (*__rhs).first)
    }
}

impl __lazy_synth_three_way_comparator_aea8 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_CcTest_ptr,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

impl __lazy_synth_three_way_comparator_7573 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const pair_const_string_SymbolInfo,
    ) -> __eager_compare_result {
        __lazy_synth_three_way_comparator_less_string_string::__Cr_call_string_ref_string_ref_ee82f(
            __lhs,
            &raw const (*__rhs).first,
        )
    }
}

#[inline]
pub unsafe fn swap_i32_81f9(__x: *mut __map_value_compare_i32_4b36, __y: *mut __map_value_compare_i32_4b36) {
    __map_value_compare_i32_4b36::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_string_cb02(__x: *mut __map_value_compare_string_5332, __y: *mut __map_value_compare_string_5332) {
    __map_value_compare_string_5332::swap(__x, __y);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_da0a {
    pub __i_: __tree_iterator_72c6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_f2ba {
    pub __i_: __tree_iterator_a890,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_85f7 {
    pub __i_: __tree_iterator_7aa8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_4e54 {
    pub __i_: __tree_iterator_5673,
}

impl __map_iterator_da0a {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_72c6) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f2ba {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_a890) -> Self { Self { __i_: __i } }
}

impl __map_iterator_85f7 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_7aa8) -> Self { Self { __i_: __i } }
}

impl __map_iterator_4e54 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_5673) -> Self { Self { __i_: __i } }
}

impl __map_iterator_f2ba {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_usize {
        pointer_traits_pair_const_i32_usize_ptr::pointer_to(__tree_iterator_a890::op_deref(&raw const (*this).__i_))
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_iterator_a890::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __map_iterator_4b37, __y: __map_iterator_4b37) -> bool {
    op_eq___tree_iterator_846b_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_iterator_f2ba_ref(__x: __map_iterator_f2ba, __y: __map_iterator_f2ba) -> bool {
    op_eq___tree_iterator_a890_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne(__x: __map_iterator_da0a, __y: __map_iterator_da0a) -> bool {
    crate::test_::cctest::copies::lib::__tree::op_ne(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_iterator_f2ba_ref(__x: __map_iterator_f2ba, __y: __map_iterator_f2ba) -> bool {
    op_ne___tree_iterator_a890_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_8fa9 {
    pub __i_: __tree_const_iterator_b927,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_ad51 {
    pub __i_: __tree_const_iterator_4338,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_const_iterator_84d7 {
    pub __i_: __tree_const_iterator_b076,
}

impl __map_const_iterator_ad51 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_4338) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_84d7 {
    #[inline]
    pub unsafe fn new(__i: __tree_const_iterator_b076) -> Self { Self { __i_: __i } }
}

impl __map_const_iterator_8fa9 {
    #[inline]
    pub unsafe fn new(__i: __map_iterator_da0a) -> Self { Self { __i_: __tree_const_iterator_b927::new(__i.__i_) } }
}

impl __map_const_iterator_ad51 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_CcTest_ptr {
        __tree_const_iterator_4338::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_84d7 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_string_SymbolInfo {
        __tree_const_iterator_b076::op_deref(&raw const (*this).__i_)
    }
}

impl __map_const_iterator_8fa9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const __Cr_pair_const_void_ptr_CodeEventEntry_1e306 {
        pointer_traits_8c9e::pointer_to(__tree_const_iterator_b927::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ad51 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_CcTest_ptr {
        pointer_traits_ac1f::pointer_to(__tree_const_iterator_4338::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_84d7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_SymbolInfo {
        pointer_traits_c6bc::pointer_to(__tree_const_iterator_b076::op_deref(&raw const (*this).__i_))
    }
}

impl __map_const_iterator_ad51 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_4338::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_84d7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __tree_const_iterator_b076::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __map_const_iterator_8fa9 {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        __tree_const_iterator_b927::op_dec(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_84d7_ref(
    __x: __map_const_iterator_84d7,
    __y: __map_const_iterator_84d7,
) -> bool {
    op_eq___tree_const_iterator_b076_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_8fa9_ref(
    __x: __map_const_iterator_8fa9,
    __y: __map_const_iterator_8fa9,
) -> bool {
    op_eq___tree_const_iterator_b927_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___map_const_iterator_ad51_ref(
    __x: __map_const_iterator_ad51,
    __y: __map_const_iterator_ad51,
) -> bool {
    op_eq___tree_const_iterator_4338_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_84d7_ref(
    __x: __map_const_iterator_84d7,
    __y: __map_const_iterator_84d7,
) -> bool {
    op_ne___tree_const_iterator_b076_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_ne___map_const_iterator_ad51_ref(
    __x: __map_const_iterator_ad51,
    __y: __map_const_iterator_ad51,
) -> bool {
    op_ne___tree_const_iterator_4338_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_const_void_ptr_CodeEventEntry {
    pub __tree_: __tree_4bb4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_i32_usize {
    pub __tree_: __tree_5b03,
}

impl rt::Destroy for map_i32_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut map_i32_usize) { map_i32_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_CcTest_ptr {
    pub __tree_: __tree_0e0f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_SymbolInfo {
    pub __tree_: __tree_70e7,
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4bb4::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_const_void_ptr_ecd6::new(rt::zeroed!(less_const_void_ptr)),
        );
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_5b03::ctor(&raw mut (*this).__tree_, __map_value_compare_i32_4b36::new(rt::zeroed!(less_i32)));
    }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_0e0f::ctor(&raw mut (*this).__tree_, __map_value_compare_string_ed35::new(rt::zeroed!(less_string)));
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_70e7::ctor(&raw mut (*this).__tree_, __map_value_compare_string_407b::new(rt::zeroed!(less_string)));
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4bb4::dtor(&raw mut (*this).__tree_); }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_5b03::dtor(&raw mut (*this).__tree_); }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_70e7::dtor(&raw mut (*this).__tree_); }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_da0a {
        __map_iterator_da0a::new(__tree_4bb4::begin(&raw mut (*this).__tree_))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __map_iterator_f2ba {
        __map_iterator_f2ba::new(__tree_5b03::begin(&raw mut (*this).__tree_))
    }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_ad51 {
        __map_const_iterator_ad51::new(__tree_0e0f::begin(&raw const (*this).__tree_))
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __map_const_iterator_84d7 {
        __map_const_iterator_84d7::new(__tree_70e7::begin(&raw const (*this).__tree_))
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_da0a {
        __map_iterator_da0a::new(__tree_4bb4::end(&raw mut (*this).__tree_))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __map_iterator_f2ba {
        __map_iterator_f2ba::new(__tree_5b03::end(&raw mut (*this).__tree_))
    }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_ad51 {
        __map_const_iterator_ad51::new(__tree_0e0f::end(&raw const (*this).__tree_))
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __map_const_iterator_84d7 {
        __map_const_iterator_84d7::new(__tree_70e7::end(&raw const (*this).__tree_))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_5b03::size(&raw const (*this).__tree_) == 0 }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_6eee::size(&raw const (*this).__tree_) == 0 }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_5b03::size(&raw const (*this).__tree_) }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn emplace_string_CcTest_ptr(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut *mut CcTest,
    ) -> pair_fd39 {
        pair_fd39::new_b321(__tree_0e0f::__emplace_unique_string_CcTest_ptr(&raw mut (*this).__tree_, __args, __args_2))
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn emplace_string_ref_SymbolInfo(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut RegexParser_SymbolInfo,
    ) -> pair_7df4 {
        pair_7df4::new_ae6f(__tree_70e7::__emplace_unique_string_ref_SymbolInfo(
            &raw mut (*this).__tree_,
            __args,
            __args_2,
        ))
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn insert_44dd(this: *mut Self, __p: *mut __Cr_pair_const_void_ptr_CodeEventEntry_9dfc6) -> pair_3665 {
        pair_3665::new_5593(__tree_4bb4::__emplace_unique_b9af(&raw mut (*this).__tree_, __p))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn insert_pair_i32_usize_0(this: *mut Self, __p: *mut pair_i32_usize) -> pair_91d8 {
        pair_91d8::new_dc8b(__tree_5b03::__emplace_unique_pair_i32_usize(&raw mut (*this).__tree_, __p))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn insert_pair_string_usize_0(this: *mut Self, __p: *mut pair_string_usize) -> pair_7d89 {
        pair_7d89::new_7d6f(__tree_6eee::__emplace_unique_pair_string_usize(&raw mut (*this).__tree_, __p))
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn erase___map_iterator_da0a(this: *mut Self, __p: __map_iterator_da0a) -> __map_iterator_da0a {
        __map_iterator_da0a::new(__tree_4bb4::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_b927::new(__p.__i_),
        ))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_f2ba) -> __map_iterator_f2ba {
        __map_iterator_f2ba::new(__tree_5b03::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_2511::new(__p.__i_),
        ))
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __map_iterator_4b37) -> __map_iterator_4b37 {
        __map_iterator_4b37::new(__tree_6eee::erase(
            &raw mut (*this).__tree_,
            __tree_const_iterator_663f::new(__p.__i_),
        ))
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *const rt::c_void) -> usize {
        __tree_4bb4::__erase_unique_const_void_ptr(&raw mut (*this).__tree_, __k)
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __m: *mut Self) {
        __tree_5b03::swap(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_string_usize {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __m: *mut Self) {
        __tree_6eee::swap(&raw mut (*this).__tree_, &raw mut (*__m).__tree_);
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const rt::c_void) -> __map_iterator_da0a {
        __map_iterator_da0a::new(__tree_4bb4::find_const_void_ptr(&raw mut (*this).__tree_, __k))
    }
}

impl map_i32_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __map_iterator_f2ba {
        __map_iterator_f2ba::new(__tree_5b03::find_i32(&raw mut (*this).__tree_, __k))
    }
}

impl map_string_SymbolInfo {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __map_const_iterator_84d7 {
        __map_const_iterator_84d7::new(__tree_70e7::find_string(&raw const (*this).__tree_, __k))
    }
}

impl map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn find_const_i8_ptr_less_string_0(
        this: *const Self,
        __k: *const *const i8,
    ) -> __map_const_iterator_ad51 {
        __map_const_iterator_ad51::new(__tree_0e0f::find_const_i8_ptr(&raw const (*this).__tree_, __k))
    }
}

impl map_const_void_ptr_CodeEventEntry {
    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const *const rt::c_void) -> __map_iterator_da0a {
        __map_iterator_da0a::new(__tree_4bb4::__upper_bound_unique_const_void_ptr(&raw mut (*this).__tree_, __k))
    }
}

#[inline]
pub unsafe fn swap_i32_usize_7521(__x: *mut map_i32_usize, __y: *mut map_i32_usize) { map_i32_usize::swap(__x, __y); }

#[inline]
pub unsafe fn swap_string_usize_7a92(__x: *mut map_string_usize, __y: *mut map_string_usize) {
    map_string_usize::swap(__x, __y);
}

impl multimap_usize_CodeEntryMapInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_203a::size(&raw const (*this).__tree_) }
}
