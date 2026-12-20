// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/regex

use crate::imports::{
    __Cr_ctor_07354, __Cr_dtor_6aa4e, __exec, __get_classname, __get_collation_name, __libcpp_verbose_abort_87ddb,
    __libcpp_verbose_abort_ade8d, ctor_locale_ref, name,
};
use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_0efd9;
use crate::lib::__algorithm::search::search_const_i8_ptr_i8_ptr;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__iterator::back_insert_iterator::{back_insert_iterator, back_inserter};
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_92ef5};
use crate::lib::__iterator::prev::__Cr_prev_T_41_58827;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__locale_dir::collate::collate_i8;
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::ctype_base::ctype_base;
use crate::lib::__locale_dir::locale::{locale, use_facet_ctype_i8};
use crate::lib::__memory::allocator::{allocator, allocator_ssub_match};
use crate::lib::__memory::pointer_traits::__to_address;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{unique_ptr___empty_state_i8, unique_ptr___loop_i8, unique_ptr___node_i8};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_9be21, make_pair_string_ref_string_ref_525, pair, pair_6dbd, pair_const_string_const_string,
};
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector___state_i8, vector_csub_match, vector_i8, vector_pair_i8_i8, vector_pair_string_string,
    vector_pair_usize_const_i8_ptr, vector_ssub_match, vector_string,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::string::{
    basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::copies::lib::__algorithm::copy::copy_ab45;
use crate::src::copies::lib::__algorithm::find::{find___wrap_iter_const_i8_ptr_i8, find_const_i8_ptr_i8};
use crate::src::copies::lib::__locale_dir::locale::use_facet_collate_i8;
use crate::src::copies::lib::__utility::pair::op_eq_i8_i8_i8_i8;

// syntax_option_type

pub type syntax_option_type = u32;
pub const icase: syntax_option_type = 1 << 0;
pub const nosubs: syntax_option_type = 1 << 1;
pub const optimize: syntax_option_type = 1 << 2;
pub const collate: syntax_option_type = 1 << 3;
pub const ECMAScript: syntax_option_type = 1 << 9;
pub const basic: syntax_option_type = 1 << 4;
pub const extended: syntax_option_type = 1 << 5;
pub const awk: syntax_option_type = 1 << 6;
pub const grep: syntax_option_type = 1 << 7;
pub const egrep: syntax_option_type = 1 << 8;
/// 1 << 9 may be used by ECMAScript
pub const multiline: syntax_option_type = 1 << 10;

#[inline]
pub unsafe fn __get_grammar(__g: syntax_option_type) -> syntax_option_type { __g & 0x3F0 }

#[inline]
pub unsafe fn op_and_syntax_option_type(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type {
    __x & __y
}

#[inline]
pub unsafe fn op_or_syntax_option_type(__x: syntax_option_type, __y: syntax_option_type) -> syntax_option_type {
    __x | __y
}

#[inline]
pub unsafe fn op_or_assign_syntax_option_type_ref(
    __x: *mut syntax_option_type,
    __y: syntax_option_type,
) -> *mut syntax_option_type {
    *__x = op_or_syntax_option_type(*__x, __y);
    __x
}

// match_flag_type

pub type match_flag_type = u32;
pub const match_default: match_flag_type = 0;
pub const match_not_bol: match_flag_type = 1 << 0;
pub const match_not_eol: match_flag_type = 1 << 1;
pub const match_not_bow: match_flag_type = 1 << 2;
pub const match_not_eow: match_flag_type = 1 << 3;
pub const match_any: match_flag_type = 1 << 4;
pub const match_not_null: match_flag_type = 1 << 5;
pub const match_continuous: match_flag_type = 1 << 6;
pub const match_prev_avail: match_flag_type = 1 << 7;
pub const format_default: match_flag_type = 0;
pub const format_sed: match_flag_type = 1 << 8;
pub const format_no_copy: match_flag_type = 1 << 9;
pub const format_first_only: match_flag_type = 1 << 10;
pub const __no_update_pos_: match_flag_type = 1 << 11;
pub const __full_match: match_flag_type = 1 << 12;

#[inline]
pub unsafe fn op_not(__x: match_flag_type) -> match_flag_type { !__x & 0x0FFF }

#[inline]
pub unsafe fn op_and(__x: match_flag_type, __y: match_flag_type) -> match_flag_type { __x & __y }

#[inline]
pub unsafe fn op_or(__x: match_flag_type, __y: match_flag_type) -> match_flag_type { __x | __y }

#[inline]
pub unsafe fn op_and_assign(__x: *mut match_flag_type, __y: match_flag_type) -> *mut match_flag_type {
    *__x = op_and(*__x, __y);
    __x
}

#[inline]
pub unsafe fn op_or_assign(__x: *mut match_flag_type, __y: match_flag_type) -> *mut match_flag_type {
    *__x = op_or(*__x, __y);
    __x
}

#[inline]
pub unsafe fn __throw_regex_error() -> ! {
    __libcpp_verbose_abort_ade8d(c"regex_error was thrown in -fno-exceptions mode".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct regex_traits_i8 {
    pub __loc_: locale,
    pub __ct_: *const ctype_i8,
    pub __col_: *const collate_i8,
}

impl regex_traits_i8 {
    #[inline]
    pub unsafe fn ctor_regex_traits_i8_ref(this: *mut Self, p1: *const Self) {
        ctor_locale_ref(&raw mut (*this).__loc_, &raw const (*p1).__loc_);
        (*this).__ct_ = (*p1).__ct_;
        (*this).__col_ = (*p1).__col_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_6aa4e(&raw mut (*this).__loc_); }

    #[inline]
    pub unsafe fn length(__p: *const i8) -> usize { char_traits_i8::__Cr_length_i8_ptr_e0c70(__p) }

    #[inline]
    pub unsafe fn translate(this: *const Self, __c: i8) -> i8 { __c }

    #[inline]
    pub unsafe fn transform_primary_i8_ptr(ret: *mut basic_string<i8>, this: *const Self, __f: *mut i8, __l: *mut i8) {
        Self::__transform_primary_i8_ptr(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn transform_primary___wrap_iter_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: __wrap_iter<*mut i8>,
        __l: __wrap_iter<*mut i8>,
    ) {
        Self::__transform_primary___wrap_iter_i8_ptr(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_collatename_i8_ptr(ret: *mut basic_string<i8>, this: *const Self, __f: *mut i8, __l: *mut i8) {
        Self::__lookup_collatename_i8_ptr(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_collatename_const_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: *const i8,
        __l: *const i8,
    ) {
        Self::__lookup_collatename_const_i8_ptr(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_classname_const_i8_ptr(
        this: *const Self,
        __f: *const i8,
        __l: *const i8,
        __icase: bool,
    ) -> u16 {
        Self::__lookup_classname_const_i8_ptr(this, __f, __l, __icase, 0)
    }

    #[inline]
    pub unsafe fn value(this: *const Self, __ch: i8, __radix: i32) -> i32 {
        Self::__regex_traits_value_i8(this, __ch, __radix)
    }

    #[inline]
    pub unsafe fn getloc(ret: *mut locale, this: *const Self) { ctor_locale_ref(ret, &raw const (*this).__loc_); }

    #[inline]
    pub unsafe fn __regex_traits_value_i8(this: *const Self, __ch: i8, __radix: i32) -> i32 {
        Self::__regex_traits_value(__ch as u8, __radix)
    }

    pub unsafe fn ctor(this: *mut Self) {
        __Cr_ctor_07354(&raw mut (*this).__loc_);
        Self::__init(this);
    }

    pub unsafe fn translate_nocase(this: *const Self, __c: i8) -> i8 { ctype_i8::tolower((*this).__ct_, __c) }

    pub unsafe fn transform_i8_ptr(ret: *mut basic_string<i8>, this: *const Self, __f: *mut i8, __l: *mut i8) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        collate_i8::transform(
            ret,
            (*this).__col_,
            <basic_string<i8>>::__Cr_data_2ff9e(s),
            <basic_string<i8>>::__Cr_data_2ff9e(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
    }

    pub unsafe fn transform___wrap_iter_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: __wrap_iter<*mut i8>,
        __l: __wrap_iter<*mut i8>,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        collate_i8::transform(
            ret,
            (*this).__col_,
            <basic_string<i8>>::__Cr_data_2ff9e(s),
            <basic_string<i8>>::__Cr_data_2ff9e(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
    }

    pub unsafe fn __init(this: *mut Self) {
        (*this).__ct_ = use_facet_ctype_i8(&raw const (*this).__loc_);
        (*this).__col_ = use_facet_collate_i8(&raw const (*this).__loc_);
    }

    pub unsafe fn __transform_primary_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: *mut i8,
        __l: *mut i8,
        p3: i8,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        collate_i8::transform(
            ret,
            (*this).__col_,
            <basic_string<i8>>::__Cr_data_const_40dc9(s),
            <basic_string<i8>>::__Cr_data_const_40dc9(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
        let _d = rt::guard(ret);
        // glibc's strxfrm() likewise writes the whole primary level first, then a
        // '\1' level separator (and a trailing '\0' after the last level); real
        // weight bytes are always >= 2.  Keep only the primary level, as above.
        let sep = <basic_string<i8>>::find(ret, 1, 0);
        if sep != usize::MAX {
            <basic_string<i8>>::erase_usize(ret, sep, usize::MAX);
        }
        core::mem::forget(_d);
    }

    pub unsafe fn __transform_primary___wrap_iter_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: __wrap_iter<*mut i8>,
        __l: __wrap_iter<*mut i8>,
        p3: i8,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        collate_i8::transform(
            ret,
            (*this).__col_,
            <basic_string<i8>>::__Cr_data_const_40dc9(s),
            <basic_string<i8>>::__Cr_data_const_40dc9(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
        let _d = rt::guard(ret);
        // glibc's strxfrm() likewise writes the whole primary level first, then a
        // '\1' level separator (and a trailing '\0' after the last level); real
        // weight bytes are always >= 2.  Keep only the primary level, as above.
        let sep = <basic_string<i8>>::find(ret, 1, 0);
        if sep != usize::MAX {
            <basic_string<i8>>::erase_usize(ret, sep, usize::MAX);
        }
        core::mem::forget(_d);
    }

    pub unsafe fn __lookup_collatename_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: *mut i8,
        __l: *mut i8,
        p3: i8,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        <basic_string<i8>>::ctor(ret);
        let _r = rt::guard(ret);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(s) {
            {
                rt::temp!(t_1, basic_string<i8>);
                __get_collation_name(t_1.p(), <basic_string<i8>>::__Cr_c_str_const_e0295(s));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
            }
            if <basic_string<i8>>::__Cr_empty_const_672c8(ret) && <basic_string<i8>>::__Cr_size_const_a6eef(s) <= 2 {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    collate_i8::transform(
                        t_2.p(),
                        (*this).__col_,
                        <basic_string<i8>>::__Cr_data_2ff9e(s),
                        <basic_string<i8>>::__Cr_data_2ff9e(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_2.live());
                }
                if <basic_string<i8>>::__Cr_size_const_a6eef(ret) == 1
                    || <basic_string<i8>>::__Cr_size_const_a6eef(ret) == 12
                {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(ret, s);
                } else {
                    <basic_string<i8>>::clear(ret);
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_collatename_const_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: *const i8,
        __l: *const i8,
        p3: i8,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor_const_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        <basic_string<i8>>::ctor(ret);
        let _r = rt::guard(ret);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(s) {
            {
                rt::temp!(t_1, basic_string<i8>);
                __get_collation_name(t_1.p(), <basic_string<i8>>::__Cr_c_str_const_e0295(s));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_1.live());
            }
            if <basic_string<i8>>::__Cr_empty_const_672c8(ret) && <basic_string<i8>>::__Cr_size_const_a6eef(s) <= 2 {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    collate_i8::transform(
                        t_2.p(),
                        (*this).__col_,
                        <basic_string<i8>>::__Cr_data_2ff9e(s),
                        <basic_string<i8>>::__Cr_data_2ff9e(s).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, t_2.live());
                }
                if <basic_string<i8>>::__Cr_size_const_a6eef(ret) == 1
                    || <basic_string<i8>>::__Cr_size_const_a6eef(ret) == 12
                {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(ret, s);
                } else {
                    <basic_string<i8>>::clear(ret);
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_classname_const_i8_ptr(
        this: *const Self,
        __f: *const i8,
        __l: *const i8,
        __icase: bool,
        p4: i8,
    ) -> u16 {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor_const_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        ctype_i8::tolower_i8_ptr(
            (*this).__ct_,
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0),
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
        __get_classname(<basic_string<i8>>::__Cr_c_str_const_e0295(s), __icase)
    }

    pub unsafe fn isctype(this: *const Self, __c: i8, __m: u16) -> bool {
        if ctype_i8::is((*this).__ct_, __m, __c) {
            return true;
        }
        __c as u8 == b'_' && (__m & 128) != 0
    }

    pub unsafe fn __regex_traits_value(mut __ch: u8, __radix: i32) -> i32 {
        // '0' <= __ch && __ch <= '7'
        if __is_07(__ch) {
            return (__ch as i32).wrapping_sub(b'0' as i32);
        }
        if __radix != 8 {
            // '8' <= __ch && __ch <= '9'
            if __is_89(__ch) {
                return (__ch as i32).wrapping_sub(b'0' as i32);
            }
            if __radix == 16 {
                __ch = __to_lower(__ch); // tolower
                if b'a' <= __ch && __ch <= b'f' {
                    return (__ch as i32).wrapping_sub(b'a' as i32 - 10);
                }
            }
        }
        -1
    }
}

#[inline]
pub unsafe fn __is_07(__c: u8) -> bool { (__c & 0xF8) == 0x30 }

#[inline]
pub unsafe fn __is_89(__c: u8) -> bool { (__c & 0xFE) == 0x38 }

#[inline]
pub unsafe fn __to_lower(__c: u8) -> u8 { __c | 0x20 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __state_i8 {
    pub __do_: i32,
    pub __first_: *const i8,
    pub __current_: *const i8,
    pub __last_: *const i8,
    pub __sub_matches_: vector_csub_match,
    pub __loop_data_: vector_pair_usize_const_i8_ptr,
    pub __node_: *const __node_i8,
    pub __flags_: match_flag_type,
    pub __at_first_: bool,
}

impl rt::Destroy for __state_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __state_i8) { __state_i8::dtor(this) }
}

impl __state_i8 {
    #[inline]
    pub unsafe fn new___state_i8_ref(p1: *mut Self) -> Self {
        Self {
            __do_: (*p1).__do_,
            __first_: (*p1).__first_,
            __current_: (*p1).__current_,
            __last_: (*p1).__last_,
            __sub_matches_: vector_csub_match::__Cr_new_T_8c437(&raw mut (*p1).__sub_matches_),
            __loop_data_: vector_pair_usize_const_i8_ptr::__Cr_new_T_8c437(&raw mut (*p1).__loop_data_),
            __node_: (*p1).__node_,
            __flags_: (*p1).__flags_,
            __at_first_: (*p1).__at_first_,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).__do_ = (*p1).__do_;
        (*this).__first_ = (*p1).__first_;
        (*this).__current_ = (*p1).__current_;
        (*this).__last_ = (*p1).__last_;
        vector_csub_match::__Cr_ctor_T_8e4d7(&raw mut (*this).__sub_matches_, &raw const (*p1).__sub_matches_);
        vector_pair_usize_const_i8_ptr::__Cr_ctor_T_0fdd7(&raw mut (*this).__loop_data_, &raw const (*p1).__loop_data_);
        (*this).__node_ = (*p1).__node_;
        (*this).__flags_ = (*p1).__flags_;
        (*this).__at_first_ = (*p1).__at_first_;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).__do_ = (*p1).__do_;
        (*this).__first_ = (*p1).__first_;
        (*this).__current_ = (*p1).__current_;
        (*this).__last_ = (*p1).__last_;
        vector_csub_match::op_assign_vector_csub_match_ref(
            &raw mut (*this).__sub_matches_,
            &raw const (*p1).__sub_matches_,
        );
        vector_pair_usize_const_i8_ptr::__Cr_op_assign_T_07a5f(
            &raw mut (*this).__loop_data_,
            &raw const (*p1).__loop_data_,
        );
        (*this).__node_ = (*p1).__node_;
        (*this).__flags_ = (*p1).__flags_;
        (*this).__at_first_ = (*p1).__at_first_;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_usize_const_i8_ptr::__Cr_dtor_6810b(&raw mut (*this).__loop_data_);
        vector_csub_match::__Cr_dtor_6810b(&raw mut (*this).__sub_matches_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __do_: 0,
            __first_: std::ptr::null::<i8>(),
            __current_: std::ptr::null::<i8>(),
            __last_: std::ptr::null::<i8>(),
            __sub_matches_: vector_csub_match::new(),
            __loop_data_: vector_pair_usize_const_i8_ptr::new(),
            __node_: std::ptr::null::<__node_i8>(),
            __flags_: 0,
            __at_first_: false,
        }
    }
}

pub type __state_i8_Enum = i32;
impl __state_i8 {
    pub const __end_state: __state_i8_Enum = -1000;
    /// -999
    pub const __consume_input: __state_i8_Enum = -999;
    /// -998
    pub const __begin_marked_expr: __state_i8_Enum = -998;
    /// -997
    pub const __end_marked_expr: __state_i8_Enum = -997;
    /// -996
    pub const __pop_state: __state_i8_Enum = -996;
    /// -995
    pub const __accept_and_consume: __state_i8_Enum = -995;
    /// -994
    pub const __accept_but_not_consume: __state_i8_Enum = -994;
    /// -993
    pub const __reject: __state_i8_Enum = -993;
    pub const __split: __state_i8_Enum = -992;
    pub const __repeat: __state_i8_Enum = -991;
}

// __node

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __node_i8_vtable {
    pub destroy: unsafe fn(*mut __node_i8),
    pub delete: unsafe fn(*mut __node_i8),
    pub __exec: unsafe fn(*const __node_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __node_i8, bool, *mut __state_i8),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __node_i8 {
    pub vptr: *const rt::Table,
}

pub static __node_i8_VTABLE: rt::Const<(rt::VTable<__node_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __node_i8_vtable {
        destroy: __node_i8::dtor,
        delete: |p0| unsafe {
            __node_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __node_i8::__exec,
        __exec_split: __node_i8::__exec_split,
    },
},));

impl __node_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const __node_i8_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn __exec(this: *const Self, p1: *mut __state_i8) {}

    #[inline]
    pub unsafe fn __exec_split(this: *const Self, p1: bool, p2: *mut __state_i8) {}
}

// __end_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_state_i8 {
    pub base: __node_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_state_i8_vtable {
    pub destroy: unsafe fn(*mut __end_state_i8),
    pub delete: unsafe fn(*mut __end_state_i8),
    pub __exec: unsafe fn(*const __end_state_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __end_state_i8, bool, *mut __state_i8),
}

pub static __end_state_i8_VTABLE: rt::Const<(rt::VTable<__end_state_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __end_state_i8_vtable {
        destroy: __end_state_i8::dtor,
        delete: |p0| unsafe {
            __end_state_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __end_state_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __end_state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __node_i8::dtor(this as *mut __node_i8); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: __node_i8::new() };
        this.base.vptr = &raw const __end_state_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) { (*__s).__do_ = __state_i8::__end_state; }
}

// __has_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __has_one_state_i8 {
    pub base: __node_i8,
    pub __first_: *mut __node_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __has_one_state_i8_vtable {
    pub destroy: unsafe fn(*mut __has_one_state_i8),
    pub delete: unsafe fn(*mut __has_one_state_i8),
    pub __exec: unsafe fn(*const __has_one_state_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __has_one_state_i8, bool, *mut __state_i8),
}

pub static __has_one_state_i8_VTABLE: rt::Const<(rt::VTable<__has_one_state_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __has_one_state_i8_vtable {
            destroy: __has_one_state_i8::dtor,
            delete: |p0| unsafe {
                __has_one_state_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: |p0, p1| unsafe { __node_i8::__exec(p0 as *const __node_i8, p1) },
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __has_one_state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __node_i8::dtor(this as *mut __node_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __node_i8::new(), __first_: __s };
        this.base.vptr = &raw const __has_one_state_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn first_const(this: *const Self) -> *mut __node_i8 { (*this).__first_ }

    #[inline]
    pub unsafe fn first(this: *mut Self) -> *mut *mut __node_i8 { &raw mut (*this).__first_ }
}

// __owns_one_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_one_state_i8 {
    pub base: __has_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_one_state_i8_vtable {
    pub destroy: unsafe fn(*mut __owns_one_state_i8),
    pub delete: unsafe fn(*mut __owns_one_state_i8),
    pub __exec: unsafe fn(*const __owns_one_state_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __owns_one_state_i8, bool, *mut __state_i8),
}

pub static __owns_one_state_i8_VTABLE: rt::Const<(rt::VTable<__owns_one_state_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __owns_one_state_i8_vtable {
            destroy: __owns_one_state_i8::dtor,
            delete: |p0| unsafe {
                __owns_one_state_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: |p0, p1| unsafe { __node_i8::__exec(p0 as *const __node_i8, p1) },
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __owns_one_state_i8 {
    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __has_one_state_i8::new(__s) };
        this.base.base.vptr = &raw const __owns_one_state_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const __owns_one_state_i8_VTABLE.0.0.slots as *const rt::Table;
        let p_1 = *__has_one_state_i8::first(this as *mut __has_one_state_i8);
        if !p_1.is_null() {
            ((**(p_1 as *const *const __node_i8_vtable)).delete)(p_1);
        }
        __has_one_state_i8::dtor(this as *mut __has_one_state_i8);
    }
}

// __empty_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_state_i8 {
    pub base: __owns_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_state_i8_vtable {
    pub destroy: unsafe fn(*mut __empty_state_i8),
    pub delete: unsafe fn(*mut __empty_state_i8),
    pub __exec: unsafe fn(*const __empty_state_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __empty_state_i8, bool, *mut __state_i8),
}

pub static __empty_state_i8_VTABLE: rt::Const<(rt::VTable<__empty_state_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __empty_state_i8_vtable {
        destroy: __empty_state_i8::dtor,
        delete: |p0| unsafe {
            __empty_state_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __empty_state_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __empty_state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s) };
        *(&raw mut this as *mut *const rt::Table) = &raw const __empty_state_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
    }
}

// __empty_non_own_state

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_non_own_state_i8 {
    pub base: __has_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __empty_non_own_state_i8_vtable {
    pub destroy: unsafe fn(*mut __empty_non_own_state_i8),
    pub delete: unsafe fn(*mut __empty_non_own_state_i8),
    pub __exec: unsafe fn(*const __empty_non_own_state_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __empty_non_own_state_i8, bool, *mut __state_i8),
}

pub static __empty_non_own_state_i8_VTABLE: rt::Const<(rt::VTable<__empty_non_own_state_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __empty_non_own_state_i8_vtable {
            destroy: __empty_non_own_state_i8::dtor,
            delete: |p0| unsafe {
                __empty_non_own_state_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __empty_non_own_state_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __empty_non_own_state_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __has_one_state_i8::dtor(this as *mut __has_one_state_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __has_one_state_i8::new(__s) };
        this.base.base.vptr = &raw const __empty_non_own_state_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        (*__s).__node_ = __has_one_state_i8::first_const(this as *const __has_one_state_i8);
    }
}

// __repeat_one_loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __repeat_one_loop_i8 {
    pub base: __has_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __repeat_one_loop_i8_vtable {
    pub destroy: unsafe fn(*mut __repeat_one_loop_i8),
    pub delete: unsafe fn(*mut __repeat_one_loop_i8),
    pub __exec: unsafe fn(*const __repeat_one_loop_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __repeat_one_loop_i8, bool, *mut __state_i8),
}

pub static __repeat_one_loop_i8_VTABLE: rt::Const<(rt::VTable<__repeat_one_loop_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __repeat_one_loop_i8_vtable {
            destroy: __repeat_one_loop_i8::dtor,
            delete: |p0| unsafe {
                __repeat_one_loop_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __repeat_one_loop_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __repeat_one_loop_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __has_one_state_i8::dtor(this as *mut __has_one_state_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __has_one_state_i8::new(__s) };
        this.base.base.vptr = &raw const __repeat_one_loop_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__repeat;
        (*__s).__node_ = __has_one_state_i8::first_const(this as *const __has_one_state_i8);
    }
}

// __owns_two_states

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_two_states_i8 {
    pub base: __owns_one_state_i8,
    pub __second_: *mut __owns_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __owns_two_states_i8_vtable {
    pub destroy: unsafe fn(*mut __owns_two_states_i8),
    pub delete: unsafe fn(*mut __owns_two_states_i8),
    pub __exec: unsafe fn(*const __owns_two_states_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __owns_two_states_i8, bool, *mut __state_i8),
}

pub static __owns_two_states_i8_VTABLE: rt::Const<(rt::VTable<__owns_two_states_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __owns_two_states_i8_vtable {
            destroy: __owns_two_states_i8::dtor,
            delete: |p0| unsafe {
                __owns_two_states_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: |p0, p1| unsafe { __node_i8::__exec(p0 as *const __node_i8, p1) },
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __owns_two_states_i8 {
    #[inline]
    pub unsafe fn new(__s1: *mut __node_i8, __s2: *mut __owns_one_state_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s1), __second_: __s2 };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __owns_two_states_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn second_const(this: *const Self) -> *mut __owns_one_state_i8 { (*this).__second_ }

    #[inline]
    pub unsafe fn second(this: *mut Self) -> *mut *mut __owns_one_state_i8 { &raw mut (*this).__second_ }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const __owns_two_states_i8_VTABLE.0.0.slots as *const rt::Table;
        if !(*this).__second_.is_null() {
            ((**((*this).__second_ as *const *const __owns_one_state_i8_vtable)).delete)((*this).__second_);
        }
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }
}

// __loop

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __loop_i8 {
    pub base: __owns_two_states_i8,
    pub __min_: usize,
    pub __max_: usize,
    pub __loop_id_: u32,
    pub __mexp_begin_: u32,
    pub __mexp_end_: u32,
    pub __greedy_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __loop_i8_vtable {
    pub destroy: unsafe fn(*mut __loop_i8),
    pub delete: unsafe fn(*mut __loop_i8),
    pub __exec: unsafe fn(*const __loop_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __loop_i8, bool, *mut __state_i8),
}

pub static __loop_i8_VTABLE: rt::Const<(rt::VTable<__loop_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __loop_i8_vtable {
        destroy: __loop_i8::dtor,
        delete: |p0| unsafe {
            __loop_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __loop_i8::__exec,
        __exec_split: __loop_i8::__exec_split,
    },
},));

impl __loop_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_two_states_i8::dtor(this as *mut __owns_two_states_i8); }

    #[inline]
    pub unsafe fn new(
        __loop_id: u32,
        __s1: *mut __node_i8,
        __s2: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
        __greedy: bool,
        __min: usize,
        __max: usize,
    ) -> Self {
        let mut this = Self {
            base: __owns_two_states_i8::new(__s1, __s2),
            __min_: __min,
            __max_: __max,
            __loop_id_: __loop_id,
            __mexp_begin_: __mexp_begin,
            __mexp_end_: __mexp_end,
            __greedy_: __greedy,
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const __loop_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn __init_repeat(this: *const Self, __s: *mut __state_i8) {
        (*vector_pair_usize_const_i8_ptr::op_index(&raw mut (*__s).__loop_data_, (*this).__loop_id_ as usize)).second =
            (*__s).__current_;
        let mut i = (*this).__mexp_begin_.wrapping_sub(1) as usize;
        while i != (*this).__mexp_end_.wrapping_sub(1) as usize {
            (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, i)).base.first = (*__s).__last_;
            (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, i)).base.second = (*__s).__last_;
            (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, i)).matched = false;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__do_ == __state_i8::__repeat {
            let p_1 = &raw mut (*vector_pair_usize_const_i8_ptr::op_index(
                &raw mut (*__s).__loop_data_,
                (*this).__loop_id_ as usize,
            ))
            .first;
            *p_1 = (*p_1).wrapping_add(1);
            let mut do_repeat = *p_1 < (*this).__max_;
            let do_alt =
                (*vector_pair_usize_const_i8_ptr::op_index(&raw mut (*__s).__loop_data_, (*this).__loop_id_ as usize))
                    .first
                    >= (*this).__min_;
            if do_repeat
                && do_alt
                && (*vector_pair_usize_const_i8_ptr::op_index(
                    &raw mut (*__s).__loop_data_,
                    (*this).__loop_id_ as usize,
                ))
                .second
                    == (*__s).__current_
            {
                do_repeat = false;
            }
            if do_repeat && do_alt {
                (*__s).__do_ = __state_i8::__split;
            } else if do_repeat {
                (*__s).__do_ = __state_i8::__accept_but_not_consume;
                (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base.base);
                Self::__init_repeat(this, __s);
            } else {
                (*__s).__do_ = __state_i8::__accept_but_not_consume;
                (*__s).__node_ =
                    &raw const (*__owns_two_states_i8::second_const(this as *const __owns_two_states_i8)).base.base;
            }
        } else {
            (*vector_pair_usize_const_i8_ptr::op_index(&raw mut (*__s).__loop_data_, (*this).__loop_id_ as usize))
                .first = 0;
            let do_repeat_2 = 0 < (*this).__max_;
            let do_alt_2 = 0 >= (*this).__min_;
            if do_repeat_2 && do_alt_2 {
                (*__s).__do_ = __state_i8::__split;
            } else if do_repeat_2 {
                (*__s).__do_ = __state_i8::__accept_but_not_consume;
                (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base.base);
                Self::__init_repeat(this, __s);
            } else {
                (*__s).__do_ = __state_i8::__accept_but_not_consume;
                (*__s).__node_ =
                    &raw const (*__owns_two_states_i8::second_const(this as *const __owns_two_states_i8)).base.base;
            }
        }
    }

    pub unsafe fn __exec_split(this: *const Self, __second: bool, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        if (*this).__greedy_ != __second {
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base.base);
            Self::__init_repeat(this, __s);
        } else {
            (*__s).__node_ =
                &raw const (*__owns_two_states_i8::second_const(this as *const __owns_two_states_i8)).base.base;
        }
    }
}

// __alternate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alternate_i8 {
    pub base: __owns_two_states_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __alternate_i8_vtable {
    pub destroy: unsafe fn(*mut __alternate_i8),
    pub delete: unsafe fn(*mut __alternate_i8),
    pub __exec: unsafe fn(*const __alternate_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __alternate_i8, bool, *mut __state_i8),
}

pub static __alternate_i8_VTABLE: rt::Const<(rt::VTable<__alternate_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __alternate_i8_vtable {
        destroy: __alternate_i8::dtor,
        delete: |p0| unsafe {
            __alternate_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __alternate_i8::__exec,
        __exec_split: __alternate_i8::__exec_split,
    },
},));

impl __alternate_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_two_states_i8::dtor(this as *mut __owns_two_states_i8); }

    #[inline]
    pub unsafe fn new(__s1: *mut __owns_one_state_i8, __s2: *mut __owns_one_state_i8) -> Self {
        let mut this = Self { base: __owns_two_states_i8::new(&raw mut (*__s1).base.base, __s2) };
        *(&raw mut this as *mut *const rt::Table) = &raw const __alternate_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) { (*__s).__do_ = __state_i8::__split; }

    pub unsafe fn __exec_split(this: *const Self, __second: bool, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        if __second {
            (*__s).__node_ =
                &raw const (*__owns_two_states_i8::second_const(this as *const __owns_two_states_i8)).base.base;
        } else {
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base.base);
        }
    }
}

// __begin_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin_marked_subexpression_i8 {
    pub base: __owns_one_state_i8,
    pub __mexp_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __begin_marked_subexpression_i8_vtable {
    pub destroy: unsafe fn(*mut __begin_marked_subexpression_i8),
    pub delete: unsafe fn(*mut __begin_marked_subexpression_i8),
    pub __exec: unsafe fn(*const __begin_marked_subexpression_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __begin_marked_subexpression_i8, bool, *mut __state_i8),
}

pub static __begin_marked_subexpression_i8_VTABLE: rt::Const<(rt::VTable<__begin_marked_subexpression_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __begin_marked_subexpression_i8_vtable {
            destroy: __begin_marked_subexpression_i8::dtor,
            delete: |p0| unsafe {
                __begin_marked_subexpression_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __begin_marked_subexpression_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __begin_marked_subexpression_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __mexp_: __mexp };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __begin_marked_subexpression_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize))
            .base
            .first = (*__s).__current_;
        (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
    }
}

// __end_marked_subexpression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_marked_subexpression_i8 {
    pub base: __owns_one_state_i8,
    pub __mexp_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __end_marked_subexpression_i8_vtable {
    pub destroy: unsafe fn(*mut __end_marked_subexpression_i8),
    pub delete: unsafe fn(*mut __end_marked_subexpression_i8),
    pub __exec: unsafe fn(*const __end_marked_subexpression_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __end_marked_subexpression_i8, bool, *mut __state_i8),
}

pub static __end_marked_subexpression_i8_VTABLE: rt::Const<(rt::VTable<__end_marked_subexpression_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __end_marked_subexpression_i8_vtable {
            destroy: __end_marked_subexpression_i8::dtor,
            delete: |p0| unsafe {
                __end_marked_subexpression_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __end_marked_subexpression_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __end_marked_subexpression_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __mexp_: __mexp };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __end_marked_subexpression_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        (*__s).__do_ = __state_i8::__accept_but_not_consume;
        (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize))
            .base
            .second = (*__s).__current_;
        (*vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize))
            .matched = true;
        (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
    }
}

// __back_ref

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_i8 {
    pub base: __owns_one_state_i8,
    pub __mexp_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_i8_vtable {
    pub destroy: unsafe fn(*mut __back_ref_i8),
    pub delete: unsafe fn(*mut __back_ref_i8),
    pub __exec: unsafe fn(*const __back_ref_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __back_ref_i8, bool, *mut __state_i8),
}

pub static __back_ref_i8_VTABLE: rt::Const<(rt::VTable<__back_ref_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __back_ref_i8_vtable {
        destroy: __back_ref_i8::dtor,
        delete: |p0| unsafe {
            __back_ref_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __back_ref_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__mexp: u32, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __mexp_: __mexp };
        *(&raw mut this as *mut *const rt::Table) = &raw const __back_ref_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*this).__mexp_ as usize > vector_csub_match::size(&raw const (*__s).__sub_matches_) {
            __throw_regex_error();
        }
        let sm = vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize);
        if (*sm).matched {
            let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
            if rt::ptr_diff((*__s).__last_, (*__s).__current_) >= len
                && __Cr_equal_T_T_T_258_0efd9::<i8>((*sm).base.first, (*sm).base.second, (*__s).__current_)
            {
                (*__s).__do_ = __state_i8::__accept_but_not_consume;
                (*__s).__current_ = (*__s).__current_.offset(len);
                (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
            } else {
                (*__s).__do_ = __state_i8::__reject;
                (*__s).__node_ = std::ptr::null::<__node_i8>();
            }
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __back_ref_icase

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_icase_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __mexp_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_icase_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __back_ref_icase_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __back_ref_icase_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __back_ref_icase_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __back_ref_icase_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __back_ref_icase_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__back_ref_icase_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __back_ref_icase_i8_regex_traits_i8_vtable {
        destroy: __back_ref_icase_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __back_ref_icase_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref_icase_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __back_ref_icase_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __back_ref_icase_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __traits: *const regex_traits_i8, __mexp: u32, __s: *mut __node_i8) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __back_ref_icase_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__mexp_ = __mexp;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        let mut jump: i32 = 0;
        let sm = vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && (*sm).matched {
                let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
                if rt::ptr_diff((*__s).__last_, (*__s).__current_) >= len {
                    for __i in 0..len {
                        if regex_traits_i8::translate_nocase(
                            &raw const (*this).__traits_,
                            *(*sm).base.first.offset(__i),
                        ) != regex_traits_i8::translate_nocase(
                            &raw const (*this).__traits_,
                            *(*__s).__current_.offset(__i),
                        ) {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    (*__s).__do_ = __state_i8::__accept_but_not_consume;
                    (*__s).__current_ = (*__s).__current_.offset(len);
                    (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
                } else {
                    (*__s).__do_ = __state_i8::__reject;
                    (*__s).__node_ = std::ptr::null::<__node_i8>();
                }
            } else {
                jump = 0;
                (*__s).__do_ = __state_i8::__reject;
                (*__s).__node_ = std::ptr::null::<__node_i8>();
            }
            break;
        }
    }
}

// __back_ref_collate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_collate_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __mexp_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __back_ref_collate_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __back_ref_collate_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __back_ref_collate_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __back_ref_collate_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __back_ref_collate_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __back_ref_collate_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__back_ref_collate_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __back_ref_collate_i8_regex_traits_i8_vtable {
        destroy: __back_ref_collate_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __back_ref_collate_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __back_ref_collate_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __back_ref_collate_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __back_ref_collate_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __traits: *const regex_traits_i8, __mexp: u32, __s: *mut __node_i8) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __back_ref_collate_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__mexp_ = __mexp;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        let mut jump: i32 = 0;
        let sm = vector_csub_match::op_index(&raw mut (*__s).__sub_matches_, (*this).__mexp_.wrapping_sub(1) as usize);
        'case: loop {
            if jump == 0 && (*sm).matched {
                let len: isize = rt::ptr_diff((*sm).base.second, (*sm).base.first);
                if rt::ptr_diff((*__s).__last_, (*__s).__current_) >= len {
                    for __i in 0..len {
                        if regex_traits_i8::translate(&raw const (*this).__traits_, *(*sm).base.first.offset(__i))
                            != regex_traits_i8::translate(&raw const (*this).__traits_, *(*__s).__current_.offset(__i))
                        {
                            jump = 1;
                            continue 'case;
                        }
                    }
                    (*__s).__do_ = __state_i8::__accept_but_not_consume;
                    (*__s).__current_ = (*__s).__current_.offset(len);
                    (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
                } else {
                    (*__s).__do_ = __state_i8::__reject;
                    (*__s).__node_ = std::ptr::null::<__node_i8>();
                }
            } else {
                jump = 0;
                (*__s).__do_ = __state_i8::__reject;
                (*__s).__node_ = std::ptr::null::<__node_i8>();
            }
            break;
        }
    }
}

// __word_boundary

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __word_boundary_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __invert_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __word_boundary_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __word_boundary_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __word_boundary_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __word_boundary_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __word_boundary_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __word_boundary_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__word_boundary_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __word_boundary_i8_regex_traits_i8_vtable {
        destroy: __word_boundary_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __word_boundary_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __word_boundary_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __word_boundary_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __word_boundary_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __traits: *const regex_traits_i8, __invert: bool, __s: *mut __node_i8) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __word_boundary_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__invert_ = __invert;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        let mut is_word_b = false;
        if (*__s).__first_ != (*__s).__last_ {
            if (*__s).__current_ == (*__s).__last_ {
                if op_and((*__s).__flags_, match_not_eow) == 0 {
                    let c = *(*__s).__current_.offset(-1);
                    is_word_b =
                        c as u8 == b'_' || regex_traits_i8::isctype(&raw const (*this).__traits_, c, ctype_base::alnum);
                }
            } else if (*__s).__current_ == (*__s).__first_ && op_and((*__s).__flags_, match_prev_avail) == 0 {
                if op_and((*__s).__flags_, match_not_bow) == 0 {
                    let c_2 = *(*__s).__current_;
                    is_word_b = c_2 as u8 == b'_'
                        || regex_traits_i8::isctype(&raw const (*this).__traits_, c_2, ctype_base::alnum);
                }
            } else {
                let c1 = *(*__s).__current_.offset(-1);
                let c2 = *(*__s).__current_;
                let is_c1_b =
                    c1 as u8 == b'_' || regex_traits_i8::isctype(&raw const (*this).__traits_, c1, ctype_base::alnum);
                let is_c2_b =
                    c2 as u8 == b'_' || regex_traits_i8::isctype(&raw const (*this).__traits_, c2, ctype_base::alnum);
                is_word_b = is_c1_b != is_c2_b;
            }
        }
        if is_word_b != (*this).__invert_ {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __l_anchor

#[inline]
pub unsafe fn __is_eol_i8(__c: i8) -> bool { __c == 13 || __c as u8 == b'\n' }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __l_anchor_multiline_i8 {
    pub base: __owns_one_state_i8,
    pub __multiline_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __l_anchor_multiline_i8_vtable {
    pub destroy: unsafe fn(*mut __l_anchor_multiline_i8),
    pub delete: unsafe fn(*mut __l_anchor_multiline_i8),
    pub __exec: unsafe fn(*const __l_anchor_multiline_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __l_anchor_multiline_i8, bool, *mut __state_i8),
}

pub static __l_anchor_multiline_i8_VTABLE: rt::Const<(rt::VTable<__l_anchor_multiline_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __l_anchor_multiline_i8_vtable {
            destroy: __l_anchor_multiline_i8::dtor,
            delete: |p0| unsafe {
                __l_anchor_multiline_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __l_anchor_multiline_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __l_anchor_multiline_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __multiline_: __multiline };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __l_anchor_multiline_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__at_first_ && (*__s).__current_ == (*__s).__first_ && op_and((*__s).__flags_, match_not_bol) == 0 {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else if (*this).__multiline_
            && !(*__s).__at_first_
            && __is_eol_i8(*__Cr_prev_T_41_58827::<i8>((*__s).__current_))
        {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __r_anchor

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __r_anchor_multiline_i8 {
    pub base: __owns_one_state_i8,
    pub __multiline_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __r_anchor_multiline_i8_vtable {
    pub destroy: unsafe fn(*mut __r_anchor_multiline_i8),
    pub delete: unsafe fn(*mut __r_anchor_multiline_i8),
    pub __exec: unsafe fn(*const __r_anchor_multiline_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __r_anchor_multiline_i8, bool, *mut __state_i8),
}

pub static __r_anchor_multiline_i8_VTABLE: rt::Const<(rt::VTable<__r_anchor_multiline_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __r_anchor_multiline_i8_vtable {
            destroy: __r_anchor_multiline_i8::dtor,
            delete: |p0| unsafe {
                __r_anchor_multiline_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __r_anchor_multiline_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __r_anchor_multiline_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__multiline: bool, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __multiline_: __multiline };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __r_anchor_multiline_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__current_ == (*__s).__last_ && op_and((*__s).__flags_, match_not_eol) == 0 {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else if (*this).__multiline_ && __is_eol_i8(*(*__s).__current_) {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __match_any

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_i8 {
    pub base: __owns_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_i8_vtable {
    pub destroy: unsafe fn(*mut __match_any_i8),
    pub delete: unsafe fn(*mut __match_any_i8),
    pub __exec: unsafe fn(*const __match_any_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __match_any_i8, bool, *mut __state_i8),
}

pub static __match_any_i8_VTABLE: rt::Const<(rt::VTable<__match_any_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __match_any_i8_vtable {
        destroy: __match_any_i8::dtor,
        delete: |p0| unsafe {
            __match_any_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_any_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __match_any_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s) };
        *(&raw mut this as *mut *const rt::Table) = &raw const __match_any_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__current_ != (*__s).__last_ && *(*__s).__current_ != 0 {
            (*__s).__do_ = __state_i8::__accept_and_consume;
            (*__s).__current_ = (*__s).__current_.add(1);
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __match_any_but_newline

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_but_newline_i8 {
    pub base: __owns_one_state_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_any_but_newline_i8_vtable {
    pub destroy: unsafe fn(*mut __match_any_but_newline_i8),
    pub delete: unsafe fn(*mut __match_any_but_newline_i8),
    pub __exec: unsafe fn(*const __match_any_but_newline_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __match_any_but_newline_i8, bool, *mut __state_i8),
}

pub static __match_any_but_newline_i8_VTABLE: rt::Const<(rt::VTable<__match_any_but_newline_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __match_any_but_newline_i8_vtable {
            destroy: __match_any_but_newline_i8::dtor,
            delete: |p0| unsafe {
                __match_any_but_newline_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: |p0, p1| unsafe { __exec(p0, p1) },
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __match_any_but_newline_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const __match_any_but_newline_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// __match_char

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_i8 {
    pub base: __owns_one_state_i8,
    pub __c_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_i8_vtable {
    pub destroy: unsafe fn(*mut __match_char_i8),
    pub delete: unsafe fn(*mut __match_char_i8),
    pub __exec: unsafe fn(*const __match_char_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __match_char_i8, bool, *mut __state_i8),
}

pub static __match_char_i8_VTABLE: rt::Const<(rt::VTable<__match_char_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __match_char_i8_vtable {
        destroy: __match_char_i8::dtor,
        delete: |p0| unsafe {
            __match_char_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __match_char_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8); }

    #[inline]
    pub unsafe fn new(__c: i8, __s: *mut __node_i8) -> Self {
        let mut this = Self { base: __owns_one_state_i8::new(__s), __c_: __c };
        *(&raw mut this as *mut *const rt::Table) = &raw const __match_char_i8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__current_ != (*__s).__last_ && *(*__s).__current_ == (*this).__c_ {
            (*__s).__do_ = __state_i8::__accept_and_consume;
            (*__s).__current_ = (*__s).__current_.add(1);
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __match_char_icase

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_icase_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __c_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_icase_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __match_char_icase_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __match_char_icase_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __match_char_icase_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __match_char_icase_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __match_char_icase_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__match_char_icase_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __match_char_icase_i8_regex_traits_i8_vtable {
        destroy: __match_char_icase_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __match_char_icase_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char_icase_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __match_char_icase_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __match_char_icase_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __traits: *const regex_traits_i8, __c: i8, __s: *mut __node_i8) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __match_char_icase_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__c_ = regex_traits_i8::translate_nocase(__traits, __c);
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__current_ != (*__s).__last_
            && regex_traits_i8::translate_nocase(&raw const (*this).__traits_, *(*__s).__current_) == (*this).__c_
        {
            (*__s).__do_ = __state_i8::__accept_and_consume;
            (*__s).__current_ = (*__s).__current_.add(1);
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __match_char_collate

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_collate_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __c_: i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __match_char_collate_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __match_char_collate_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __match_char_collate_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __match_char_collate_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __match_char_collate_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __match_char_collate_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__match_char_collate_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __match_char_collate_i8_regex_traits_i8_vtable {
        destroy: __match_char_collate_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __match_char_collate_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __match_char_collate_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __match_char_collate_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __match_char_collate_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __traits: *const regex_traits_i8, __c: i8, __s: *mut __node_i8) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __match_char_collate_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__c_ = regex_traits_i8::translate(__traits, __c);
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        if (*__s).__current_ != (*__s).__last_
            && regex_traits_i8::translate(&raw const (*this).__traits_, *(*__s).__current_) == (*this).__c_
        {
            (*__s).__do_ = __state_i8::__accept_and_consume;
            (*__s).__current_ = (*__s).__current_.add(1);
            (*__s).__node_ = __has_one_state_i8::first_const(&raw const (*this).base.base);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

// __bracket_expression

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bracket_expression_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __traits_: regex_traits_i8,
    pub __chars_: vector_i8,
    pub __neg_chars_: vector_i8,
    pub __ranges_: vector_pair_string_string,
    pub __digraphs_: vector_pair_i8_i8,
    pub __equivalences_: vector_string,
    pub __mask_: u16,
    pub __neg_mask_: u16,
    pub __negate_: bool,
    pub __icase_: bool,
    pub __collate_: bool,
    pub __might_have_digraph_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __bracket_expression_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __bracket_expression_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __bracket_expression_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __bracket_expression_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __bracket_expression_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __bracket_expression_i8_regex_traits_i8_VTABLE: rt::Const<(
    rt::VTable<__bracket_expression_i8_regex_traits_i8_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: __bracket_expression_i8_regex_traits_i8_vtable {
        destroy: __bracket_expression_i8_regex_traits_i8::dtor,
        delete: |p0| unsafe {
            __bracket_expression_i8_regex_traits_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        __exec: __bracket_expression_i8_regex_traits_i8::__exec,
        __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
    },
},));

impl __bracket_expression_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __bracket_expression_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_617c0(&raw mut (*this).__equivalences_);
        vector_pair_i8_i8::__Cr_dtor_6810b(&raw mut (*this).__digraphs_);
        vector_pair_string_string::__Cr_dtor_5f2f3(&raw mut (*this).__ranges_);
        vector_i8::__Cr_dtor_6810b(&raw mut (*this).__neg_chars_);
        vector_i8::__Cr_dtor_6810b(&raw mut (*this).__chars_);
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        __traits: *const regex_traits_i8,
        __s: *mut __node_i8,
        __negate: bool,
        __icase: bool,
        __collate: bool,
    ) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __bracket_expression_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, __traits);
        (*this).__chars_ = vector_i8::new();
        (*this).__neg_chars_ = vector_i8::new();
        (*this).__ranges_ = vector_pair_string_string::new();
        (*this).__digraphs_ = vector_pair_i8_i8::new();
        (*this).__equivalences_ = vector_string::new();
        (*this).__mask_ = 0;
        (*this).__neg_mask_ = 0;
        (*this).__negate_ = __negate;
        (*this).__icase_ = __icase;
        (*this).__collate_ = __collate;
        (*this).__might_have_digraph_ = {
            rt::temp!(t_2, locale);
            rt::temp!(t_1, basic_string<i8>);
            name(t_1.p(), {
                regex_traits_i8::getloc(t_2.p(), &raw const (*this).__traits_);
                t_2.live()
            });
            !op_eq_i8_char_traits_i8_allocator_i8(t_1.live(), c"C".as_ptr())
        };
    }

    #[inline]
    pub unsafe fn __add_char(this: *mut Self, __c: i8) {
        if (*this).__icase_ {
            vector_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__chars_,
                regex_traits_i8::translate_nocase(&raw const (*this).__traits_, __c),
            );
        } else if (*this).__collate_ {
            vector_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__chars_,
                regex_traits_i8::translate(&raw const (*this).__traits_, __c),
            );
        } else {
            vector_i8::__Cr_push_back_T_7444b(&raw mut (*this).__chars_, __c);
        }
    }

    #[inline]
    pub unsafe fn __add_neg_char(this: *mut Self, __c: i8) {
        if (*this).__icase_ {
            vector_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__neg_chars_,
                regex_traits_i8::translate_nocase(&raw const (*this).__traits_, __c),
            );
        } else if (*this).__collate_ {
            vector_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__neg_chars_,
                regex_traits_i8::translate(&raw const (*this).__traits_, __c),
            );
        } else {
            vector_i8::__Cr_push_back_T_7444b(&raw mut (*this).__neg_chars_, __c);
        }
    }

    #[inline]
    pub unsafe fn __add_range(this: *mut Self, __b: *mut basic_string<i8>, __e: *mut basic_string<i8>) {
        if (*this).__collate_ {
            if (*this).__icase_ {
                let mut i: usize = 0;
                while i < <basic_string<i8>>::__Cr_size_const_a6eef(__b) {
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, i) = regex_traits_i8::translate_nocase(
                        &raw const (*this).__traits_,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, i),
                    );
                    i = i.wrapping_add(1);
                }
                let mut i_2: usize = 0;
                while i_2 < <basic_string<i8>>::__Cr_size_const_a6eef(__e) {
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, i_2) = regex_traits_i8::translate_nocase(
                        &raw const (*this).__traits_,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, i_2),
                    );
                    i_2 = i_2.wrapping_add(1);
                }
            } else {
                let mut i_3: usize = 0;
                while i_3 < <basic_string<i8>>::__Cr_size_const_a6eef(__b) {
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, i_3) = regex_traits_i8::translate(
                        &raw const (*this).__traits_,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, i_3),
                    );
                    i_3 = i_3.wrapping_add(1);
                }
                let mut i_4: usize = 0;
                while i_4 < <basic_string<i8>>::__Cr_size_const_a6eef(__e) {
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, i_4) = regex_traits_i8::translate(
                        &raw const (*this).__traits_,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, i_4),
                    );
                    i_4 = i_4.wrapping_add(1);
                }
            }
            {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_1, pair_const_string_const_string);
                make_pair_string_ref_string_ref_525(
                    t_1.p(),
                    {
                        regex_traits_i8::transform___wrap_iter_i8_ptr(
                            t_2.p(),
                            &raw const (*this).__traits_,
                            <basic_string<i8>>::__Cr_begin_97e26(__b),
                            <basic_string<i8>>::end(__b),
                        );
                        t_2.live()
                    },
                    {
                        regex_traits_i8::transform___wrap_iter_i8_ptr(
                            t_3.p(),
                            &raw const (*this).__traits_,
                            <basic_string<i8>>::__Cr_begin_97e26(__e),
                            <basic_string<i8>>::end(__e),
                        );
                        t_3.live()
                    },
                );
                vector_pair_string_string::__Cr_push_back_pair_string_string_ref_1411f(
                    &raw mut (*this).__ranges_,
                    t_1.live(),
                );
            }
        } else {
            if <basic_string<i8>>::__Cr_size_const_a6eef(__b) != 1
                || <basic_string<i8>>::__Cr_size_const_a6eef(__e) != 1
                || char_traits_i8::lt(
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, 0),
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, 0),
                )
            {
                __throw_regex_error();
            }
            if (*this).__icase_ {
                *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, 0) = regex_traits_i8::translate_nocase(
                    &raw const (*this).__traits_,
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__b, 0),
                );
                *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, 0) = regex_traits_i8::translate_nocase(
                    &raw const (*this).__traits_,
                    *<basic_string<i8>>::__Cr_op_index_usize_7901d(__e, 0),
                );
            }
            {
                rt::temp!(t_4, pair_const_string_const_string);
                make_pair_string_ref_string_ref_525(t_4.p(), __b, __e);
                vector_pair_string_string::__Cr_push_back_pair_string_string_ref_1411f(
                    &raw mut (*this).__ranges_,
                    t_4.live(),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn __add_digraph(this: *mut Self, __c1: i8, __c2: i8) {
        if (*this).__icase_ {
            vector_pair_i8_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__digraphs_,
                __Cr_make_pair_T_T_525_9be21::<i8, i8>(
                    regex_traits_i8::translate_nocase(&raw const (*this).__traits_, __c1),
                    regex_traits_i8::translate_nocase(&raw const (*this).__traits_, __c2),
                ),
            );
        } else if (*this).__collate_ {
            vector_pair_i8_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__digraphs_,
                __Cr_make_pair_T_T_525_9be21::<i8, i8>(
                    regex_traits_i8::translate(&raw const (*this).__traits_, __c1),
                    regex_traits_i8::translate(&raw const (*this).__traits_, __c2),
                ),
            );
        } else {
            vector_pair_i8_i8::__Cr_push_back_T_780bf(
                &raw mut (*this).__digraphs_,
                __Cr_make_pair_T_T_525_9be21::<i8, i8>(__c1, __c2),
            );
        }
    }

    #[inline]
    pub unsafe fn __add_equivalence(this: *mut Self, __s: *const basic_string<i8>) {
        vector_string::__Cr_push_back_string_ref_ccded(&raw mut (*this).__equivalences_, __s);
    }

    #[inline]
    pub unsafe fn __add_class(this: *mut Self, __mask: u16) { (*this).__mask_ |= __mask; }

    #[inline]
    pub unsafe fn __add_neg_class(this: *mut Self, __mask: u16) { (*this).__neg_mask_ |= __mask; }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        let mut found = false;
        let mut consumed: u32 = 0;
        '__exit: {
            if (*__s).__current_ != (*__s).__last_ {
                consumed = consumed.wrapping_add(1);
                if (*this).__might_have_digraph_ {
                    let next = __Cr_next_T_isize_28_92ef5::<i8>((*__s).__current_, 1);
                    if next != (*__s).__last_ {
                        let mut ch2 = pair::<i8, i8>::__Cr_new_T_T_141_d5787(*(*__s).__current_, *next);
                        if (*this).__icase_ {
                            ch2.first = regex_traits_i8::translate_nocase(&raw const (*this).__traits_, ch2.first);
                            ch2.second = regex_traits_i8::translate_nocase(&raw const (*this).__traits_, ch2.second);
                        } else if (*this).__collate_ {
                            ch2.first = regex_traits_i8::translate(&raw const (*this).__traits_, ch2.first);
                            ch2.second = regex_traits_i8::translate(&raw const (*this).__traits_, ch2.second);
                        }
                        if {
                            rt::temp!(t_1, basic_string<i8>);
                            regex_traits_i8::lookup_collatename_i8_ptr(
                                t_1.p(),
                                &raw const (*this).__traits_,
                                &raw mut ch2.first,
                                (&raw mut ch2.first).add(2),
                            );
                            !<basic_string<i8>>::__Cr_empty_const_672c8(t_1.live())
                        } {
                            // __ch2 is a digraph in this locale
                            consumed = consumed.wrapping_add(1);
                            for __i in 0..vector_pair_i8_i8::size(&raw const (*this).__digraphs_) {
                                if op_eq_i8_i8_i8_i8(
                                    ch2,
                                    *vector_pair_i8_i8::op_index_const(&raw const (*this).__digraphs_, __i),
                                ) {
                                    found = true;
                                    break '__exit;
                                }
                            }
                            if (*this).__collate_ && !vector_pair_string_string::empty(&raw const (*this).__ranges_) {
                                let mut s2 = rt::room!(basic_string<i8>);
                                regex_traits_i8::transform_i8_ptr(
                                    &raw mut s2,
                                    &raw const (*this).__traits_,
                                    &raw mut ch2.first,
                                    (&raw mut ch2.first).add(2),
                                );
                                let _s2 = rt::guard(&raw mut s2);
                                for __i in 0..vector_pair_string_string::size(&raw const (*this).__ranges_) {
                                    if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                                        op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
                                            &raw const (*vector_pair_string_string::op_index_const(
                                                &raw const (*this).__ranges_,
                                                __i,
                                            ))
                                            .first,
                                            &raw const s2,
                                        ),
                                        _CmpUnspecifiedParam { _empty: 0 },
                                    ) && __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                                        op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
                                            &raw const s2,
                                            &raw const (*vector_pair_string_string::op_index_const(
                                                &raw const (*this).__ranges_,
                                                __i,
                                            ))
                                            .second,
                                        ),
                                        _CmpUnspecifiedParam { _empty: 0 },
                                    ) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if !vector_string::empty(&raw const (*this).__equivalences_) {
                                let mut s2_2 = rt::room!(basic_string<i8>);
                                regex_traits_i8::transform_primary_i8_ptr(
                                    &raw mut s2_2,
                                    &raw const (*this).__traits_,
                                    &raw mut ch2.first,
                                    (&raw mut ch2.first).add(2),
                                );
                                let _s2_2 = rt::guard(&raw mut s2_2);
                                for __i in 0..vector_string::size(&raw const (*this).__equivalences_) {
                                    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                                        &raw const s2_2,
                                        vector_string::op_index_const(&raw const (*this).__equivalences_, __i),
                                    ) {
                                        found = true;
                                        break '__exit;
                                    }
                                }
                            }
                            if regex_traits_i8::isctype(&raw const (*this).__traits_, ch2.first, (*this).__mask_)
                                && regex_traits_i8::isctype(&raw const (*this).__traits_, ch2.second, (*this).__mask_)
                            {
                                found = true;
                                break '__exit;
                            }
                            if !regex_traits_i8::isctype(&raw const (*this).__traits_, ch2.first, (*this).__neg_mask_)
                                && !regex_traits_i8::isctype(
                                    &raw const (*this).__traits_,
                                    ch2.second,
                                    (*this).__neg_mask_,
                                )
                            {
                                found = true;
                                break '__exit;
                            }
                            break '__exit;
                        }
                    }
                }
                // test *__s.__current_ as not a digraph
                let mut ch = *(*__s).__current_;
                if (*this).__icase_ {
                    ch = regex_traits_i8::translate_nocase(&raw const (*this).__traits_, ch);
                } else if (*this).__collate_ {
                    ch = regex_traits_i8::translate(&raw const (*this).__traits_, ch);
                }
                for __i in 0..vector_i8::size(&raw const (*this).__chars_) {
                    if ch == *vector_i8::op_index_const(&raw const (*this).__chars_, __i) {
                        found = true;
                        break '__exit;
                    }
                }
                // When there's at least one of __neg_chars_ and __neg_mask_, the set
                // of "__found" chars is
                //   union(complement(union(__neg_chars_, __neg_mask_)),
                //         other cases...)
                //
                // It doesn't make sense to check this when there are no __neg_chars_
                // and no __neg_mask_.
                if !((*this).__neg_mask_ == 0 && vector_i8::empty(&raw const (*this).__neg_chars_)) {
                    let in_neg_mask = regex_traits_i8::isctype(&raw const (*this).__traits_, ch, (*this).__neg_mask_);
                    let in_neg_chars = !__Cr_op_eq_T_T_1f82b::<i8>(
                        find___wrap_iter_const_i8_ptr_i8(
                            vector_i8::begin_const(&raw const (*this).__neg_chars_),
                            vector_i8::end_const(&raw const (*this).__neg_chars_),
                            ch,
                        ),
                        vector_i8::end_const(&raw const (*this).__neg_chars_),
                    );
                    if !(in_neg_mask || in_neg_chars) {
                        found = true;
                        break '__exit;
                    }
                }
                if !vector_pair_string_string::empty(&raw const (*this).__ranges_) {
                    let mut s2_3 = rt::room!(basic_string<i8>);
                    if (*this).__collate_ {
                        regex_traits_i8::transform_i8_ptr(
                            &raw mut s2_3,
                            &raw const (*this).__traits_,
                            &raw mut ch,
                            (&raw mut ch).add(1),
                        );
                    } else {
                        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
                            &raw mut s2_3,
                            1,
                            ch,
                            rt::zeroed!(allocator<i8>),
                        );
                    }
                    let _s2_3 = rt::guard(&raw mut s2_3);
                    for __i in 0..vector_pair_string_string::size(&raw const (*this).__ranges_) {
                        if __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
                                &raw const (*vector_pair_string_string::op_index_const(
                                    &raw const (*this).__ranges_,
                                    __i,
                                ))
                                .first,
                                &raw const s2_3,
                            ),
                            _CmpUnspecifiedParam { _empty: 0 },
                        ) && __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
                            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
                                &raw const s2_3,
                                &raw const (*vector_pair_string_string::op_index_const(
                                    &raw const (*this).__ranges_,
                                    __i,
                                ))
                                .second,
                            ),
                            _CmpUnspecifiedParam { _empty: 0 },
                        ) {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if !vector_string::empty(&raw const (*this).__equivalences_) {
                    let mut s2_4 = rt::room!(basic_string<i8>);
                    regex_traits_i8::transform_primary_i8_ptr(
                        &raw mut s2_4,
                        &raw const (*this).__traits_,
                        &raw mut ch,
                        (&raw mut ch).add(1),
                    );
                    let _s2_4 = rt::guard(&raw mut s2_4);
                    for __i in 0..vector_string::size(&raw const (*this).__equivalences_) {
                        if op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                            &raw const s2_4,
                            vector_string::op_index_const(&raw const (*this).__equivalences_, __i),
                        ) {
                            found = true;
                            break '__exit;
                        }
                    }
                }
                if regex_traits_i8::isctype(&raw const (*this).__traits_, ch, (*this).__mask_) {
                    found = true;
                }
            } else {
                found = (*this).__negate_; // force reject
            }
        }
        if found != (*this).__negate_ {
            (*__s).__do_ = __state_i8::__accept_and_consume;
            (*__s).__current_ = (*__s).__current_.offset(consumed as isize);
            (*__s).__node_ = __has_one_state_i8::first_const(this as *const __has_one_state_i8);
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct regex {
    pub __traits_: regex_traits_i8,
    pub __flags_: syntax_option_type,
    pub __marked_count_: u32,
    pub __loop_count_: u32,
    pub __open_count_: i32,
    pub __start_: shared_ptr<__empty_state_i8>,
    pub __end_: *mut __owns_one_state_i8,
}

impl rt::Destroy for regex {
    #[inline(always)]
    unsafe fn destroy(this: *mut regex) { regex::dtor(this) }
}

impl regex {
    #[inline]
    pub unsafe fn ctor_regex_ref(this: *mut Self, p1: *const Self) {
        regex_traits_i8::ctor_regex_traits_i8_ref(&raw mut (*this).__traits_, &raw const (*p1).__traits_);
        (*this).__flags_ = (*p1).__flags_;
        (*this).__marked_count_ = (*p1).__marked_count_;
        (*this).__loop_count_ = (*p1).__loop_count_;
        (*this).__open_count_ = (*p1).__open_count_;
        (*this).__start_ = <shared_ptr<__empty_state_i8>>::__Cr_new_T_d58d3((*p1).__start_);
        (*this).__end_ = (*p1).__end_;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <shared_ptr<__empty_state_i8>>::dtor(&raw mut (*this).__start_);
        regex_traits_i8::dtor(&raw mut (*this).__traits_);
    }

    pub const ECMAScript: syntax_option_type = ECMAScript;

    pub const basic: syntax_option_type = basic;

    pub const extended: syntax_option_type = extended;

    pub const awk: syntax_option_type = awk;

    pub const grep: syntax_option_type = grep;

    pub const egrep: syntax_option_type = egrep;

    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        regex_traits_i8::ctor(&raw mut (*this).__traits_);
        (*this).__flags_ = ECMAScript;
        (*this).__marked_count_ = 0;
        (*this).__loop_count_ = 0;
        (*this).__open_count_ = 0;
        (*this).__start_ = <shared_ptr<__empty_state_i8>>::__Cr_new_2f63b();
        (*this).__end_ = std::ptr::null_mut::<__owns_one_state_i8>();
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr(this: *mut Self, __p: *const i8, __f: syntax_option_type) {
        regex_traits_i8::ctor(&raw mut (*this).__traits_);
        (*this).__flags_ = __f;
        (*this).__marked_count_ = 0;
        (*this).__loop_count_ = 0;
        (*this).__open_count_ = 0;
        (*this).__start_ = <shared_ptr<__empty_state_i8>>::__Cr_new_2f63b();
        (*this).__end_ = std::ptr::null_mut::<__owns_one_state_i8>();
        Self::__init_const_i8_ptr(this, __p, __p.add(regex_traits_i8::length(__p)));
    }

    /// const operations:
    #[inline]
    pub unsafe fn mark_count(this: *const Self) -> u32 { (*this).__marked_count_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> syntax_option_type { (*this).__flags_ }

    #[inline]
    pub unsafe fn __loop_count(this: *const Self) -> u32 { (*this).__loop_count_ }

    #[inline]
    pub unsafe fn __use_multiline(this: *const Self) -> bool {
        __get_grammar((*this).__flags_) == 512 && op_and_syntax_option_type((*this).__flags_, 1024) != 0
    }

    #[inline]
    pub unsafe fn __push_greedy_inf_repeat(
        this: *mut Self,
        __min: usize,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        Self::__push_loop(this, __min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, true);
    }

    #[inline]
    pub unsafe fn __push_nongreedy_inf_repeat(
        this: *mut Self,
        __min: usize,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) {
        Self::__push_loop(this, __min, usize::MAX, __s, __mexp_begin as usize, __mexp_end as usize, false);
    }

    pub unsafe fn __init_const_i8_ptr(this: *mut Self, __first: *const i8, __last: *const i8) {
        if __get_grammar((*this).__flags_) == 0 {
            op_or_assign_syntax_option_type_ref(&raw mut (*this).__flags_, ECMAScript);
        }
        let temp = Self::__parse_const_i8_ptr(this, __first, __last);
        if temp != __last {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse_const_i8_ptr(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        {
            let mut h = unique_ptr___node_i8::new_165(rt::new_at(
                rt::operator_new(size_of::<__end_state_i8>()) as *mut __end_state_i8,
                __end_state_i8::new(),
            ) as *mut __node_i8);
            let _h = rt::guard(&raw mut h);
            <shared_ptr<__empty_state_i8>>::reset___empty_state_i8_0(
                &raw mut (*this).__start_,
                rt::new_at(
                    rt::operator_new(size_of::<__empty_state_i8>()) as *mut __empty_state_i8,
                    __empty_state_i8::new(h.get()),
                ),
            );
            unique_ptr___node_i8::release(&raw mut h);
            (*this).__end_ = (*this).__start_.get() as *mut __owns_one_state_i8;
        }
        match __get_grammar((*this).__flags_) {
            Self::ECMAScript => {
                __first = Self::__parse_ecma_exp_const_i8_ptr(this, __first, __last);
            }
            Self::basic => {
                __first = Self::__parse_basic_reg_exp_const_i8_ptr(this, __first, __last);
            }
            Self::extended | Self::awk => {
                __first = Self::__parse_extended_reg_exp_const_i8_ptr(this, __first, __last);
            }
            Self::grep => {
                __first = Self::__parse_grep_const_i8_ptr(this, __first, __last);
            }
            Self::egrep => {
                __first = Self::__parse_egrep_const_i8_ptr(this, __first, __last);
            }
            _ => {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_basic_reg_exp_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'^' {
                Self::__push_l_anchor(this);
                __first = __first.add(1);
            }
            if __first != __last {
                __first = Self::__parse_RE_expression_const_i8_ptr(this, __first, __last);
                if __first != __last {
                    let temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                    if temp == __last && *__first as u8 == b'$' {
                        Self::__push_r_anchor(this);
                        __first = __first.add(1);
                    }
                }
            }
            if __first != __last {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_extended_reg_exp_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let sa = (*this).__end_;
        let mut temp = Self::__parse_ERE_branch_const_i8_ptr(this, __first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = (*this).__end_;
            __first = __first.add(1);
            temp = Self::__parse_ERE_branch_const_i8_ptr(this, __first, __last);
            if temp == __first {
                __throw_regex_error();
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ERE_branch_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = Self::__parse_ERE_expression_const_i8_ptr(this, __first, __last);
        if temp == __first {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = Self::__parse_ERE_expression_const_i8_ptr(this, __first, __last);
            if temp == __first {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ERE_expression_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let e = (*this).__end_;
        let mexp_begin = (*this).__marked_count_;
        let mut temp = Self::__parse_one_char_or_coll_elem_ERE_const_i8_ptr(this, __first, __last);
        if temp == __first && temp != __last {
            match *temp as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    temp = temp.add(1);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    temp = temp.add(1);
                }
                b'(' => {
                    Self::__push_begin_marked_subexpression(this);
                    let temp_count = (*this).__marked_count_;
                    (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                    temp = temp.add(1);
                    temp = Self::__parse_extended_reg_exp_const_i8_ptr(this, temp, __last);
                    if temp == __last || *temp as u8 != b')' {
                        __throw_regex_error();
                    }
                    Self::__push_end_marked_subexpression(this, temp_count);
                    (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                    temp = temp.add(1);
                }
                _ => {}
            }
        }
        if temp != __first {
            temp = Self::__parse_ERE_dupl_symbol_const_i8_ptr(
                this,
                temp,
                __last,
                e,
                mexp_begin.wrapping_add(1),
                (*this).__marked_count_.wrapping_add(1),
            );
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_RE_expression_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        loop {
            let temp = Self::__parse_simple_RE_const_i8_ptr(this, __first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_RE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let e = (*this).__end_;
            let mexp_begin = (*this).__marked_count_;
            let temp = Self::__parse_nondupl_RE_const_i8_ptr(this, __first, __last);
            if temp != __first {
                __first = Self::__parse_RE_dupl_symbol_const_i8_ptr(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count_.wrapping_add(1),
                );
            }
        }
        __first
    }

    pub unsafe fn __parse_nondupl_RE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = __first;
        __first = Self::__parse_one_char_or_coll_elem_RE_const_i8_ptr(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_Back_open_paren_const_i8_ptr(this, __first, __last);
            if temp != __first {
                Self::__push_begin_marked_subexpression(this);
                let temp_count = (*this).__marked_count_;
                __first = Self::__parse_RE_expression_const_i8_ptr(this, temp, __last);
                temp = Self::__parse_Back_close_paren_const_i8_ptr(this, __first, __last);
                if temp == __first {
                    __throw_regex_error();
                }
                Self::__push_end_marked_subexpression(this, temp_count);
                __first = temp;
            } else {
                __first = Self::__parse_BACKREF_const_i8_ptr(this, __first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_RE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = Self::__parse_ORD_CHAR_const_i8_ptr(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_QUOTED_CHAR_const_i8_ptr(this, __first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    Self::__push_match_any(this);
                    temp = temp.add(1);
                } else {
                    temp = Self::__parse_bracket_expression_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ERE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let mut temp = Self::__parse_ORD_CHAR_ERE_const_i8_ptr(this, __first, __last);
        if temp == __first {
            temp = Self::__parse_QUOTED_CHAR_ERE_const_i8_ptr(this, __first, __last);
            if temp == __first {
                if temp != __last && *temp as u8 == b'.' {
                    Self::__push_match_any(this);
                    temp = temp.add(1);
                } else {
                    temp = Self::__parse_bracket_expression_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_Back_open_paren_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'(' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_close_paren_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b')' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_open_brace_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'{' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_close_brace_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 && *temp as u8 == b'}' {
                    temp = temp.add(1);
                    __first = temp;
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_BACKREF_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last && *__first == 92 && Self::__test_back_ref(this, *temp) {
                temp = temp.add(1);
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_ORD_CHAR_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp == __last && *__first as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first as u8 == b'.' || *__first == 92 || *__first as u8 == b'[' {
                return __first;
            }
            Self::__push_char(this, *__first);
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_ORD_CHAR_ERE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if (*this).__open_count_ == 0 {
                        Self::__push_char(this, *__first);
                        __first = __first.add(1);
                    }
                }
                _ => {
                    Self::__push_char(this, *__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_QUOTED_CHAR_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            Self::__push_char(this, *temp);
                            temp = temp.add(1);
                            __first = temp;
                        }
                        _ => {}
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_QUOTED_CHAR_ERE_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if temp != __last {
                if *__first == 92 {
                    match *temp as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            Self::__push_char(this, *temp);
                            temp = temp.add(1);
                            __first = temp;
                        }
                        _ => {
                            if __get_grammar((*this).__flags_) == 64 {
                                __first = __first.add(1);
                                __first = Self::__parse_awk_escape_const_i8_ptr(
                                    this,
                                    __first,
                                    __last,
                                    std::ptr::null_mut::<basic_string<i8>>(),
                                );
                            } else if Self::__test_back_ref(this, *temp) {
                                temp = temp.add(1);
                                __first = temp;
                            }
                        }
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_RE_dupl_symbol_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'*' {
                Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                __first = __first.add(1);
            } else {
                let mut temp = Self::__parse_Back_open_brace_const_i8_ptr(this, __first, __last);
                if temp != __first {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = Self::__parse_DUP_COUNT_const_i8_ptr(this, __first, __last, &raw mut min);
                    if temp == __first {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __first == __last {
                        __throw_regex_error();
                    }
                    if *__first as u8 != b',' {
                        temp = Self::__parse_Back_close_brace_const_i8_ptr(this, __first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        Self::__push_loop(
                            this,
                            min as usize,
                            min as usize,
                            __s,
                            __mexp_begin as usize,
                            __mexp_end as usize,
                            true,
                        );
                        __first = temp;
                    } else {
                        __first = __first.add(1); // consume ','
                        let mut max: i32 = -1;
                        __first = Self::__parse_DUP_COUNT_const_i8_ptr(this, __first, __last, &raw mut max);
                        temp = Self::__parse_Back_close_brace_const_i8_ptr(this, __first, __last);
                        if temp == __first {
                            __throw_regex_error();
                        }
                        if max == -1 {
                            Self::__push_greedy_inf_repeat(this, min as usize, __s, __mexp_begin, __mexp_end);
                        } else {
                            if max < min {
                                __throw_regex_error();
                            }
                            Self::__push_loop(
                                this,
                                min as usize,
                                max as usize,
                                __s,
                                __mexp_begin as usize,
                                __mexp_end as usize,
                                true,
                            );
                        }
                        __first = temp;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ERE_dupl_symbol_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> *const i8 {
        if __first != __last {
            let grammar = __get_grammar((*this).__flags_);
            match *__first as u8 {
                b'*' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_nongreedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_nongreedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __first = __first.add(1);
                    if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                        __first = __first.add(1);
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    __first = __first.add(1);
                    let mut temp = Self::__parse_DUP_COUNT_const_i8_ptr(this, __first, __last, &raw mut min);
                    if temp == __first {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __first == __last {
                        __throw_regex_error();
                    }
                    match *__first as u8 {
                        b'}' => {
                            __first = __first.add(1);
                            if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                __first = __first.add(1);
                                Self::__push_loop(
                                    this,
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    false,
                                );
                            } else {
                                Self::__push_loop(
                                    this,
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    true,
                                );
                            }
                        }
                        b',' => {
                            __first = __first.add(1);
                            if __first == __last {
                                __throw_regex_error();
                            }
                            if *__first as u8 == b'}' {
                                __first = __first.add(1);
                                if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                    __first = __first.add(1);
                                    Self::__push_nongreedy_inf_repeat(
                                        this,
                                        min as usize,
                                        __s,
                                        __mexp_begin,
                                        __mexp_end,
                                    );
                                } else {
                                    Self::__push_greedy_inf_repeat(this, min as usize, __s, __mexp_begin, __mexp_end);
                                }
                            } else {
                                let mut max: i32 = -1;
                                temp = Self::__parse_DUP_COUNT_const_i8_ptr(this, __first, __last, &raw mut max);
                                if temp == __first {
                                    __throw_regex_error();
                                }
                                __first = temp;
                                if __first == __last || *__first as u8 != b'}' {
                                    __throw_regex_error();
                                }
                                __first = __first.add(1);
                                if max < min {
                                    __throw_regex_error();
                                }
                                if grammar == 512 && __first != __last && *__first as u8 == b'?' {
                                    __first = __first.add(1);
                                    Self::__push_loop(
                                        this,
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        false,
                                    );
                                } else {
                                    Self::__push_loop(
                                        this,
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        true,
                                    );
                                }
                            }
                        }
                        _ => {
                            __throw_regex_error();
                        }
                    }
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_bracket_expression_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last && *__first as u8 == b'[' {
            __first = __first.add(1);
            if __first == __last {
                __throw_regex_error();
            }
            let mut negate = false;
            if *__first as u8 == b'^' {
                __first = __first.add(1);
                negate = true;
            }
            let ml = Self::__start_matching_list(this, negate);
            // __ml owned by *this
            if __first == __last {
                __throw_regex_error();
            }
            if __get_grammar((*this).__flags_) != 512 && *__first as u8 == b']' {
                __bracket_expression_i8_regex_traits_i8::__add_char(ml, b']' as i8);
                __first = __first.add(1);
            }
            __first = Self::__parse_follow_list_const_i8_ptr(this, __first, __last, ml);
            if __first == __last {
                __throw_regex_error();
            }
            if *__first as u8 == b'-' {
                __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'-' as i8);
                __first = __first.add(1);
            }
            if __first == __last || *__first as u8 != b']' {
                __throw_regex_error();
            }
            __first = __first.add(1);
        }
        __first
    }

    pub unsafe fn __parse_follow_list_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> *const i8 {
        if __first != __last {
            loop {
                let temp = Self::__parse_expression_term_const_i8_ptr(this, __first, __last, __ml);
                if temp == __first {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> *const i8 {
        if __first != __last && *__first as u8 != b']' {
            let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            rt::local!(start_range, basic_string<i8>);
            <basic_string<i8>>::ctor(start_range);
            let _start_range = rt::guard(start_range);
            if temp != __last && *__first as u8 == b'[' {
                if *temp as u8 == b'=' {
                    temp = temp.add(1);
                    return Self::__parse_equivalence_class_const_i8_ptr(this, temp, __last, __ml);
                } else if *temp as u8 == b':' {
                    temp = temp.add(1);
                    return Self::__parse_character_class_const_i8_ptr(this, temp, __last, __ml);
                } else if *temp as u8 == b'.' {
                    temp = temp.add(1);
                    __first = Self::__parse_collating_symbol_const_i8_ptr(this, temp, __last, start_range);
                }
            }
            let grammar = __get_grammar((*this).__flags_);
            if <basic_string<i8>>::__Cr_empty_const_672c8(start_range) {
                if (grammar == 512 || grammar == 64) && *__first == 92 {
                    if grammar == 512 {
                        __first = __first.add(1);
                        __first = Self::__parse_class_escape_const_i8_ptr(this, __first, __last, start_range, __ml);
                    } else {
                        __first = __first.add(1);
                        __first = Self::__parse_awk_escape_const_i8_ptr(this, __first, __last, start_range);
                    }
                } else {
                    <basic_string<i8>>::op_assign(start_range, *__first);
                    __first = __first.add(1);
                }
            }
            if __first != __last && *__first as u8 != b']' {
                temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                if temp != __last && *__first as u8 == b'-' && *temp as u8 != b']' {
                    // parse a range
                    rt::local!(end_range, basic_string<i8>);
                    <basic_string<i8>>::ctor(end_range);
                    let _end_range = rt::guard(end_range);
                    __first = temp;
                    temp = temp.add(1);
                    if temp != __last && *__first as u8 == b'[' && *temp as u8 == b'.' {
                        temp = temp.add(1);
                        __first = Self::__parse_collating_symbol_const_i8_ptr(this, temp, __last, end_range);
                    } else if (grammar == 512 || grammar == 64) && *__first == 92 {
                        if grammar == 512 {
                            __first = __first.add(1);
                            __first = Self::__parse_class_escape_const_i8_ptr(this, __first, __last, end_range, __ml);
                        } else {
                            __first = __first.add(1);
                            __first = Self::__parse_awk_escape_const_i8_ptr(this, __first, __last, end_range);
                        }
                    } else {
                        <basic_string<i8>>::op_assign(end_range, *__first);
                        __first = __first.add(1);
                    }
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), start_range);
                        __bracket_expression_i8_regex_traits_i8::__add_range(__ml, t_1.live(), {
                            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), end_range);
                            t_2.live()
                        });
                    }
                } else if !<basic_string<i8>>::__Cr_empty_const_672c8(start_range) {
                    if <basic_string<i8>>::__Cr_size_const_a6eef(start_range) == 1 {
                        __bracket_expression_i8_regex_traits_i8::__add_char(
                            __ml,
                            *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 0),
                        );
                    } else {
                        __bracket_expression_i8_regex_traits_i8::__add_digraph(
                            __ml,
                            *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 0),
                            *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 1),
                        );
                    }
                }
            } else if !<basic_string<i8>>::__Cr_empty_const_672c8(start_range) {
                if <basic_string<i8>>::__Cr_size_const_a6eef(start_range) == 1 {
                    __bracket_expression_i8_regex_traits_i8::__add_char(
                        __ml,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 0),
                    );
                } else {
                    __bracket_expression_i8_regex_traits_i8::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 0),
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(start_range, 1),
                    );
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_class_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> *const i8 {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            0 => {
                <basic_string<i8>>::op_assign(__str, *__first);
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                <basic_string<i8>>::op_assign(__str, 8);
                __first = __first.add(1);
                return __first;
            }
            b'd' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::digit);
                __first = __first.add(1);
                return __first;
            }
            b'D' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::digit);
                __first = __first.add(1);
                return __first;
            }
            b's' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::space);
                __first = __first.add(1);
                return __first;
            }
            b'S' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::space);
                __first = __first.add(1);
                return __first;
            }
            b'w' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::alnum);
                __bracket_expression_i8_regex_traits_i8::__add_char(__ml, b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            b'W' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::alnum);
                __bracket_expression_i8_regex_traits_i8::__add_neg_char(__ml, b'_' as i8);
                __first = __first.add(1);
                return __first;
            }
            _ => {}
        }
        __first = Self::__parse_character_escape_const_i8_ptr(this, __first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
    ) -> *const i8 {
        if __first == __last {
            __throw_regex_error();
        }
        match *__first as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, *__first);
                } else {
                    Self::__push_char(this, *__first);
                }
                __first = __first.add(1);
                return __first;
            }
            b'a' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 7);
                } else {
                    Self::__push_char(this, 7);
                }
                __first = __first.add(1);
                return __first;
            }
            b'b' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 8);
                } else {
                    Self::__push_char(this, 8);
                }
                __first = __first.add(1);
                return __first;
            }
            b'f' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xC);
                } else {
                    Self::__push_char(this, 0xC);
                }
                __first = __first.add(1);
                return __first;
            }
            b'n' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xA);
                } else {
                    Self::__push_char(this, 0xA);
                }
                __first = __first.add(1);
                return __first;
            }
            b'r' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xD);
                } else {
                    Self::__push_char(this, 0xD);
                }
                __first = __first.add(1);
                return __first;
            }
            b't' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 9);
                } else {
                    Self::__push_char(this, 9);
                }
                __first = __first.add(1);
                return __first;
            }
            b'v' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xB);
                } else {
                    Self::__push_char(this, 0xB);
                }
                __first = __first.add(1);
                return __first;
            }
            _ => {}
        }
        if b'0' as i8 <= *__first && *__first <= b'7' as i8 {
            let mut val = (*__first as u32).wrapping_sub(b'0' as u32);
            __first = __first.add(1);
            if __first != __last && (b'0' as i8 <= *__first && *__first <= b'7' as i8) {
                val = 8u32.wrapping_mul(val).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                __first = __first.add(1);
                if __first != __last && (b'0' as i8 <= *__first && *__first <= b'7' as i8) {
                    val = 8u32.wrapping_mul(val).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                    __first = __first.add(1);
                }
            }
            if !__str.is_null() {
                <basic_string<i8>>::op_assign(__str, val as i8);
            } else {
                Self::__push_char(this, val as i8);
            }
        } else {
            __throw_regex_error();
        }
        __first
    }

    pub unsafe fn __parse_equivalence_class_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> *const i8 {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut equal_close as *mut i8,
            (&raw mut equal_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        let mut collate_name = rt::room!(basic_string<i8>);
        regex_traits_i8::lookup_collatename_const_i8_ptr(
            &raw mut collate_name,
            &raw const (*this).__traits_,
            __first,
            temp,
        );
        let _collate_name = rt::guard(&raw mut collate_name);
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const collate_name) {
            __throw_regex_error();
        }
        let mut equiv_name = rt::room!(basic_string<i8>);
        regex_traits_i8::transform_primary___wrap_iter_i8_ptr(
            &raw mut equiv_name,
            &raw const (*this).__traits_,
            <basic_string<i8>>::__Cr_begin_97e26(&raw mut collate_name),
            <basic_string<i8>>::end(&raw mut collate_name),
        );
        let _equiv_name = rt::guard(&raw mut equiv_name);
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const equiv_name) {
            __bracket_expression_i8_regex_traits_i8::__add_equivalence(__ml, &raw const equiv_name);
        } else {
            match <basic_string<i8>>::__Cr_size_const_a6eef(&raw const collate_name) {
                1 => {
                    __bracket_expression_i8_regex_traits_i8::__add_char(
                        __ml,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut collate_name, 0),
                    );
                }
                2 => {
                    __bracket_expression_i8_regex_traits_i8::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut collate_name, 0),
                        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut collate_name, 1),
                    );
                }
                _ => {
                    __throw_regex_error();
                }
            }
        }
        __first = __Cr_next_T_isize_28_92ef5::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> *const i8 {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut colon_close as *mut i8,
            (&raw mut colon_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = regex_traits_i8::lookup_classname_const_i8_ptr(
            &raw const (*this).__traits_,
            __first,
            temp,
            op_and_syntax_option_type((*this).__flags_, 1) != 0,
        );
        if class_type == 0 {
            __throw_regex_error();
        }
        __bracket_expression_i8_regex_traits_i8::__add_class(__ml, class_type);
        __first = __Cr_next_T_isize_28_92ef5::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __col_sym: *mut basic_string<i8>,
    ) -> *const i8 {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut dot_close as *mut i8,
            (&raw mut dot_close as *mut i8).add(2),
        );
        if temp == __last {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::temp!(t_1, basic_string<i8>);
            regex_traits_i8::lookup_collatename_const_i8_ptr(t_1.p(), &raw const (*this).__traits_, __first, temp);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__col_sym, t_1.live());
        }
        match <basic_string<i8>>::__Cr_size_const_a6eef(__col_sym) {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = __Cr_next_T_isize_28_92ef5::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_DUP_COUNT_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __c: *mut i32,
    ) -> *const i8 {
        if __first != __last {
            let mut val = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 10);
            if val != -1 {
                *__c = val;
                __first = __first.add(1);
                while __first != __last && {
                    val = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c = (*__c).wrapping_mul(10);
                    *__c = (*__c).wrapping_add(val);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        let sa = (*this).__end_;
        let mut temp = Self::__parse_alternative_const_i8_ptr(this, __first, __last);
        if temp == __first {
            Self::__push_empty(this);
        }
        __first = temp;
        while __first != __last && *__first as u8 == b'|' {
            let sb = (*this).__end_;
            __first = __first.add(1);
            temp = Self::__parse_alternative_const_i8_ptr(this, __first, __last);
            if temp == __first {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        loop {
            let temp = Self::__parse_term_const_i8_ptr(this, __first, __last);
            if temp == __first {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term_const_i8_ptr(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let mut temp = Self::__parse_assertion_const_i8_ptr(this, __first, __last);
        if temp == __first {
            let e = (*this).__end_;
            let mexp_begin = (*this).__marked_count_;
            temp = Self::__parse_atom_const_i8_ptr(this, __first, __last);
            if temp != __first {
                __first = Self::__parse_ERE_dupl_symbol_const_i8_ptr(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count_.wrapping_add(1),
                );
            }
        } else {
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_assertion_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __first = __first.add(1);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __first = __first.add(1);
                }
                b'\\' => {
                    let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                    if temp != __last {
                        if *temp as u8 == b'b' {
                            Self::__push_word_boundary(this, false);
                            temp = temp.add(1);
                            __first = temp;
                        } else if *temp as u8 == b'B' {
                            Self::__push_word_boundary(this, true);
                            temp = temp.add(1);
                            __first = temp;
                        }
                    }
                }
                b'(' => {
                    let mut temp_2 = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                    if temp_2 != __last && *temp_2 as u8 == b'?' {
                        temp_2 = temp_2.add(1);
                        if temp_2 != __last {
                            match *temp_2 as u8 {
                                b'=' => {
                                    rt::local!(exp, Self);
                                    Self::ctor(exp);
                                    let _exp = rt::guard(exp);
                                    (*exp).__flags_ = (*this).__flags_;
                                    temp_2 = temp_2.add(1);
                                    temp_2 = Self::__parse_const_i8_ptr(exp, temp_2, __last);
                                    let mexp = (*exp).__marked_count_;
                                    Self::__push_lookahead(this, exp, false, (*this).__marked_count_);
                                    (*this).__marked_count_ = (*this).__marked_count_.wrapping_add(mexp);
                                    if temp_2 == __last || *temp_2 as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    temp_2 = temp_2.add(1);
                                    __first = temp_2;
                                }
                                b'!' => {
                                    rt::local!(exp_2, Self);
                                    Self::ctor(exp_2);
                                    let _exp_2 = rt::guard(exp_2);
                                    (*exp_2).__flags_ = (*this).__flags_;
                                    temp_2 = temp_2.add(1);
                                    temp_2 = Self::__parse_const_i8_ptr(exp_2, temp_2, __last);
                                    let mexp_2 = (*exp_2).__marked_count_;
                                    Self::__push_lookahead(this, exp_2, true, (*this).__marked_count_);
                                    (*this).__marked_count_ = (*this).__marked_count_.wrapping_add(mexp_2);
                                    if temp_2 == __last || *temp_2 as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    temp_2 = temp_2.add(1);
                                    __first = temp_2;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_const_i8_ptr(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'.' => {
                    Self::__push_match_any_but_newline(this);
                    __first = __first.add(1);
                }
                b'\\' => {
                    __first = Self::__parse_atom_escape_const_i8_ptr(this, __first, __last);
                }
                b'[' => {
                    __first = Self::__parse_bracket_expression_const_i8_ptr(this, __first, __last);
                }
                b'(' => {
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    let mut temp = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                    if temp != __last && *__first as u8 == b'?' && *temp as u8 == b':' {
                        (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                        temp = temp.add(1);
                        __first = Self::__parse_ecma_exp_const_i8_ptr(this, temp, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                        __first = __first.add(1);
                    } else {
                        Self::__push_begin_marked_subexpression(this);
                        let temp_count = (*this).__marked_count_;
                        (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                        __first = Self::__parse_ecma_exp_const_i8_ptr(this, __first, __last);
                        if __first == __last || *__first as u8 != b')' {
                            __throw_regex_error();
                        }
                        Self::__push_end_marked_subexpression(this, temp_count);
                        (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                        __first = __first.add(1);
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = Self::__parse_pattern_character_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last && *__first == 92 {
            let t1 = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
            if t1 == __last {
                __throw_regex_error();
            }
            let mut t2 = Self::__parse_decimal_escape_const_i8_ptr(this, t1, __last);
            if t2 != t1 {
                __first = t2;
            } else {
                t2 = Self::__parse_character_class_escape_const_i8_ptr(this, t1, __last);
                if t2 != t1 {
                    __first = t2;
                } else {
                    t2 = Self::__parse_character_escape_const_i8_ptr(
                        this,
                        t1,
                        __last,
                        std::ptr::null_mut::<basic_string<i8>>(),
                    );
                    if t2 != t1 {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            if *__first as u8 == b'0' {
                Self::__push_char(this, 0);
                __first = __first.add(1);
            } else if b'1' as i8 <= *__first && *__first <= b'9' as i8 {
                let mut v = (*__first as u32).wrapping_sub(b'0' as u32);
                __first = __first.add(1);
                while __first != __last && b'0' as i8 <= *__first && *__first <= b'9' as i8 {
                    if v >= u32::MAX / 10 {
                        __throw_regex_error();
                    }
                    v = 10u32.wrapping_mul(v).wrapping_add(*__first as u32).wrapping_sub(b'0' as u32);
                    __first = __first.add(1);
                }
                if v == 0 || v > Self::mark_count(this) {
                    __throw_regex_error();
                }
                Self::__push_back_ref(this, v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            let mut ml = std::ptr::null_mut::<__bracket_expression_i8_regex_traits_i8>();
            match *__first as u8 {
                b'd' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::digit);
                    __first = __first.add(1);
                }
                b'D' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::digit);
                    __first = __first.add(1);
                }
                b's' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::space);
                    __first = __first.add(1);
                }
                b'S' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::space);
                    __first = __first.add(1);
                }
                b'w' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::alnum);
                    __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'_' as i8);
                    __first = __first.add(1);
                }
                b'W' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::alnum);
                    __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'_' as i8);
                    __first = __first.add(1);
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
        __str: *mut basic_string<i8>,
    ) -> *const i8 {
        if __first != __last {
            let mut t = std::ptr::null::<i8>();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on_1 = *__first as u8;
            match on_1 {
                b'f' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xC);
                    } else {
                        Self::__push_char(this, 0xC);
                    }
                    __first = __first.add(1);
                }
                b'n' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xA);
                    } else {
                        Self::__push_char(this, 0xA);
                    }
                    __first = __first.add(1);
                }
                b'r' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xD);
                    } else {
                        Self::__push_char(this, 0xD);
                    }
                    __first = __first.add(1);
                }
                b't' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 9);
                    } else {
                        Self::__push_char(this, 9);
                    }
                    __first = __first.add(1);
                }
                b'v' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xB);
                    } else {
                        Self::__push_char(this, 0xB);
                    }
                    __first = __first.add(1);
                }
                b'c' => {
                    t = __Cr_next_T_isize_28_92ef5::<i8>(__first, 1);
                    if t != __last {
                        if (b'A' as i8 <= *t && *t <= b'Z' as i8) || (b'a' as i8 <= *t && *t <= b'z' as i8) {
                            if !__str.is_null() {
                                <basic_string<i8>>::op_assign(__str, (*t as i32 % 32) as i8);
                            } else {
                                Self::__push_char(this, (*t as i32 % 32) as i8);
                            }
                            t = t.add(1);
                            __first = t;
                        } else {
                            __throw_regex_error();
                        }
                    } else {
                        __throw_regex_error();
                    }
                }
                b'u' | b'x' => {
                    if on_1 == b'u' {
                        __first = __first.add(1);
                        if __first == __last {
                            __throw_regex_error();
                        }
                        hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __first = __first.add(1);
                        if __first == __last {
                            __throw_regex_error();
                        }
                        hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __first = __first.add(1);
                    if __first == __last {
                        __throw_regex_error();
                    }
                    hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first, 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, sum as i8);
                    } else {
                        Self::__push_char(this, sum as i8);
                    }
                    __first = __first.add(1);
                }
                b'0' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0);
                    } else {
                        Self::__push_char(this, 0);
                    }
                    __first = __first.add(1);
                }
                _ => {
                    if !regex_traits_i8::isctype(&raw const (*this).__traits_, *__first, ctype_base::alnum) {
                        if !__str.is_null() {
                            <basic_string<i8>>::op_assign(__str, *__first);
                        } else {
                            Self::__push_char(this, *__first);
                        }
                        __first = __first.add(1);
                    } else {
                        __throw_regex_error();
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_pattern_character_const_i8_ptr(
        this: *mut Self,
        mut __first: *const i8,
        __last: *const i8,
    ) -> *const i8 {
        if __first != __last {
            match *__first as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    Self::__push_char(this, *__first);
                    __first = __first.add(1);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep_const_i8_ptr(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let sa = (*this).__end_;
        let mut t1 = find_const_i8_ptr_i8(__first, __last, b'\n' as i8);
        if t1 != __first {
            Self::__parse_basic_reg_exp_const_i8_ptr(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find_const_i8_ptr_i8(__first, __last, b'\n' as i8);
            let sb = (*this).__end_;
            if t1 != __first {
                Self::__parse_basic_reg_exp_const_i8_ptr(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep_const_i8_ptr(this: *mut Self, mut __first: *const i8, __last: *const i8) -> *const i8 {
        let sa = (*this).__end_;
        let mut t1 = find_const_i8_ptr_i8(__first, __last, b'\n' as i8);
        if t1 != __first {
            Self::__parse_extended_reg_exp_const_i8_ptr(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if __first != __last {
            __first = __first.add(1);
        }
        while __first != __last {
            t1 = find_const_i8_ptr_i8(__first, __last, b'\n' as i8);
            let sb = (*this).__end_;
            if t1 != __first {
                Self::__parse_extended_reg_exp_const_i8_ptr(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if __first != __last {
                __first = __first.add(1);
            }
        }
        __first
    }

    pub unsafe fn __test_back_ref(this: *mut Self, __c: i8) -> bool {
        let val = regex_traits_i8::value(&raw const (*this).__traits_, __c, 10) as u32;
        if val >= 1 && val <= 9 {
            if val > Self::mark_count(this) {
                __throw_regex_error();
            }
            Self::__push_back_ref(this, val as i32);
            return true;
        }
        false
    }

    pub unsafe fn __push_loop(
        this: *mut Self,
        __min: usize,
        __max: usize,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: usize,
        __mexp_end: usize,
        __greedy: bool,
    ) {
        let mut e1 = unique_ptr___empty_state_i8::new_165(rt::new_at(
            rt::operator_new(size_of::<__empty_state_i8>()) as *mut __empty_state_i8,
            __empty_state_i8::new(*__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
        ));
        let _e1 = rt::guard(&raw mut e1);
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = std::ptr::null_mut::<__node_i8>();
        let mut e2 = unique_ptr___loop_i8::new_165(rt::new_at(
            rt::operator_new(size_of::<__loop_i8>()) as *mut __loop_i8,
            __loop_i8::new(
                (*this).__loop_count_,
                *__has_one_state_i8::first(__s as *mut __has_one_state_i8),
                e1.get() as *mut __owns_one_state_i8,
                __mexp_begin as u32,
                __mexp_end as u32,
                __greedy,
                __min,
                __max,
            ),
        ));
        let _e2 = rt::guard(&raw mut e2);
        *__has_one_state_i8::first(__s as *mut __has_one_state_i8) = std::ptr::null_mut::<__node_i8>();
        unique_ptr___empty_state_i8::release(&raw mut e1);
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__repeat_one_loop_i8>()) as *mut __repeat_one_loop_i8,
            __repeat_one_loop_i8::new(&raw mut (*e2.get()).base.base.base.base),
        ))
        .base
        .base;
        (*this).__end_ = *__owns_two_states_i8::second(e2.op_arrow() as *mut __owns_two_states_i8);
        *__has_one_state_i8::first(__s as *mut __has_one_state_i8) =
            &raw mut (*unique_ptr___loop_i8::release(&raw mut e2)).base.base.base.base;
        (*this).__loop_count_ = (*this).__loop_count_.wrapping_add(1);
    }

    pub unsafe fn __push_char(this: *mut Self, __c: i8) {
        if op_and_syntax_option_type(Self::flags(this), 1) != 0 {
            let p_1 = rt::operator_new(size_of::<__match_char_icase_i8_regex_traits_i8>())
                as *mut __match_char_icase_i8_regex_traits_i8;
            __match_char_icase_i8_regex_traits_i8::ctor(
                p_1,
                &raw const (*this).__traits_,
                __c,
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            );
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*p_1).base.base.base;
        } else if op_and_syntax_option_type(Self::flags(this), 8) != 0 {
            let p_2 = rt::operator_new(size_of::<__match_char_collate_i8_regex_traits_i8>())
                as *mut __match_char_collate_i8_regex_traits_i8;
            __match_char_collate_i8_regex_traits_i8::ctor(
                p_2,
                &raw const (*this).__traits_,
                __c,
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            );
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*p_2).base.base.base;
        } else {
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__match_char_i8>()) as *mut __match_char_i8,
                __match_char_i8::new(__c, *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
            ))
            .base
            .base
            .base;
        }
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_begin_marked_subexpression(this: *mut Self) {
        if op_and_syntax_option_type((*this).__flags_, 2) == 0 {
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__begin_marked_subexpression_i8>()) as *mut __begin_marked_subexpression_i8,
                __begin_marked_subexpression_i8::new(
                    {
                        (*this).__marked_count_ = (*this).__marked_count_.wrapping_add(1);
                        (*this).__marked_count_
                    },
                    *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
                ),
            ))
            .base
            .base
            .base;
            (*this).__end_ =
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
        }
    }

    pub unsafe fn __push_end_marked_subexpression(this: *mut Self, __sub: u32) {
        if op_and_syntax_option_type((*this).__flags_, 2) == 0 {
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__end_marked_subexpression_i8>()) as *mut __end_marked_subexpression_i8,
                __end_marked_subexpression_i8::new(
                    __sub,
                    *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
                ),
            ))
            .base
            .base
            .base;
            (*this).__end_ =
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
        }
    }

    pub unsafe fn __push_l_anchor(this: *mut Self) {
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__l_anchor_multiline_i8>()) as *mut __l_anchor_multiline_i8,
            __l_anchor_multiline_i8::new(
                Self::__use_multiline(this),
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            ),
        ))
        .base
        .base
        .base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_r_anchor(this: *mut Self) {
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__r_anchor_multiline_i8>()) as *mut __r_anchor_multiline_i8,
            __r_anchor_multiline_i8::new(
                Self::__use_multiline(this),
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            ),
        ))
        .base
        .base
        .base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_match_any(this: *mut Self) {
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__match_any_i8>()) as *mut __match_any_i8,
            __match_any_i8::new(*__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
        ))
        .base
        .base
        .base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_match_any_but_newline(this: *mut Self) {
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__match_any_but_newline_i8>()) as *mut __match_any_but_newline_i8,
            __match_any_but_newline_i8::new(*__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
        ))
        .base
        .base
        .base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_empty(this: *mut Self) {
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_state_i8>()) as *mut __empty_state_i8,
            __empty_state_i8::new(*__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
        ))
        .base
        .base
        .base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_word_boundary(this: *mut Self, __invert: bool) {
        let p_1 = rt::operator_new(size_of::<__word_boundary_i8_regex_traits_i8>())
            as *mut __word_boundary_i8_regex_traits_i8;
        __word_boundary_i8_regex_traits_i8::ctor(
            p_1,
            &raw const (*this).__traits_,
            __invert,
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
        );
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*p_1).base.base.base;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_back_ref(this: *mut Self, __i: i32) {
        if op_and_syntax_option_type(Self::flags(this), 1) != 0 {
            let p_1 = rt::operator_new(size_of::<__back_ref_icase_i8_regex_traits_i8>())
                as *mut __back_ref_icase_i8_regex_traits_i8;
            __back_ref_icase_i8_regex_traits_i8::ctor(
                p_1,
                &raw const (*this).__traits_,
                __i as u32,
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            );
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*p_1).base.base.base;
        } else if op_and_syntax_option_type(Self::flags(this), 8) != 0 {
            let p_2 = rt::operator_new(size_of::<__back_ref_collate_i8_regex_traits_i8>())
                as *mut __back_ref_collate_i8_regex_traits_i8;
            __back_ref_collate_i8_regex_traits_i8::ctor(
                p_2,
                &raw const (*this).__traits_,
                __i as u32,
                *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            );
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*p_2).base.base.base;
        } else {
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
                rt::operator_new(size_of::<__back_ref_i8>()) as *mut __back_ref_i8,
                __back_ref_i8::new(__i as u32, *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
            ))
            .base
            .base
            .base;
        }
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __push_alternation(this: *mut Self, __sa: *mut __owns_one_state_i8, __ea: *mut __owns_one_state_i8) {
        *__has_one_state_i8::first(__sa as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__alternate_i8>()) as *mut __alternate_i8,
            __alternate_i8::new(
                *__has_one_state_i8::first(__sa as *mut __has_one_state_i8) as *mut __owns_one_state_i8,
                *__has_one_state_i8::first(__ea as *mut __has_one_state_i8) as *mut __owns_one_state_i8,
            ),
        ))
        .base
        .base
        .base
        .base;
        *__has_one_state_i8::first(__ea as *mut __has_one_state_i8) = std::ptr::null_mut::<__node_i8>();
        *__has_one_state_i8::first(__ea as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_state_i8>()) as *mut __empty_state_i8,
            __empty_state_i8::new(*__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8)),
        ))
        .base
        .base
        .base;
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = std::ptr::null_mut::<__node_i8>();
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = &raw mut (*rt::new_at(
            rt::operator_new(size_of::<__empty_non_own_state_i8>()) as *mut __empty_non_own_state_i8,
            __empty_non_own_state_i8::new(*__has_one_state_i8::first(__ea as *mut __has_one_state_i8)),
        ))
        .base
        .base;
        (*this).__end_ = *__has_one_state_i8::first(__ea as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __start_matching_list(
        this: *mut Self,
        __negate: bool,
    ) -> *mut __bracket_expression_i8_regex_traits_i8 {
        let r = rt::operator_new(size_of::<__bracket_expression_i8_regex_traits_i8>())
            as *mut __bracket_expression_i8_regex_traits_i8;
        __bracket_expression_i8_regex_traits_i8::ctor(
            r,
            &raw const (*this).__traits_,
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            __negate,
            op_and_syntax_option_type((*this).__flags_, 1) != 0,
            op_and_syntax_option_type((*this).__flags_, 8) != 0,
        );
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = r as *mut __node_i8;
        (*this).__end_ = r as *mut __owns_one_state_i8;
        r
    }

    pub unsafe fn __push_lookahead(this: *mut Self, __exp: *const Self, __invert: bool, __mexp: u32) {
        let p_1 = rt::operator_new(size_of::<__lookahead_i8_regex_traits_i8>()) as *mut __lookahead_i8_regex_traits_i8;
        __lookahead_i8_regex_traits_i8::ctor(
            p_1,
            __exp,
            __invert,
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8),
            __mexp,
        );
        *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) = p_1 as *mut __node_i8;
        (*this).__end_ =
            *__has_one_state_i8::first((*this).__end_ as *mut __has_one_state_i8) as *mut __owns_one_state_i8;
    }

    pub unsafe fn __match_at_start_ecma_allocator_csub_match(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        let mut states = vector___state_i8::new();
        let _states = rt::guard(&raw mut states);
        let st = &raw mut (*(*this).__start_.get()).base.base.base;
        if !st.is_null() {
            let mut unmatched = sub_match::<*const i8>::__Cr_new_85752();
            unmatched.base.first = __last;
            unmatched.base.second = __last;
            unmatched.matched = false;
            vector___state_i8::push_back___state_i8_ref(&raw mut states, &mut rt::scoped(__state_i8::new()).0);
            (*vector___state_i8::back(&raw mut states)).__do_ = 0;
            (*vector___state_i8::back(&raw mut states)).__first_ = __first;
            (*vector___state_i8::back(&raw mut states)).__current_ = __first;
            (*vector___state_i8::back(&raw mut states)).__last_ = __last;
            vector_csub_match::resize_csub_match_ref(
                &raw mut (*vector___state_i8::back(&raw mut states)).__sub_matches_,
                Self::mark_count(this) as usize,
                &raw const unmatched,
            );
            vector_pair_usize_const_i8_ptr::__Cr_resize_usize_caa4e(
                &raw mut (*vector___state_i8::back(&raw mut states)).__loop_data_,
                Self::__loop_count(this) as usize,
            );
            (*vector___state_i8::back(&raw mut states)).__node_ = st;
            (*vector___state_i8::back(&raw mut states)).__flags_ = __flags;
            (*vector___state_i8::back(&raw mut states)).__at_first_ = __at_first;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = vector___state_i8::back(&raw mut states);
                if !(*s).__node_.is_null() {
                    ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec)((*s).__node_, s);
                }
                match (*s).__do_ {
                    __state_i8::__end_state => 'switch: {
                        if op_and(__flags, match_not_null) != 0 && (*s).__current_ == __first {
                            vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                            break 'switch;
                        }
                        if op_and(__flags, __full_match) != 0 && (*s).__current_ != __last {
                            vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                            break 'switch;
                        }
                        (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.first = __first;
                        (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.second =
                            __Cr_next_T_isize_28_92ef5::<i8>(__first, rt::ptr_diff((*s).__current_, __first));
                        (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).matched = true;
                        let mut i: u32 = 0;
                        while (i as usize) < vector_csub_match::size(&raw const (*s).__sub_matches_) {
                            sub_match::<*const i8>::op_assign(
                                vector_csub_match::op_index(&raw mut (*__m).__matches_, i.wrapping_add(1) as usize),
                                vector_csub_match::op_index(&raw mut (*s).__sub_matches_, i as usize),
                            );
                            i = i.wrapping_add(1);
                        }
                        return true;
                    }
                    __state_i8::__accept_and_consume | __state_i8::__repeat | __state_i8::__accept_but_not_consume => {}
                    __state_i8::__split => {
                        rt::local!(snext, __state_i8);
                        __state_i8::ctor(snext, s);
                        let _snext = rt::guard(snext);
                        ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec_split)((*s).__node_, true, s);
                        ((**((*snext).__node_ as *const *const __node_i8_vtable)).__exec_split)(
                            (*snext).__node_,
                            false,
                            snext,
                        );
                        vector___state_i8::push_back___state_i8_ref(&raw mut states, snext);
                    }
                    __state_i8::__reject => {
                        vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if vector___state_i8::empty(&raw const states) {
                    break;
                }
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_nosubs_allocator_csub_match(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        let mut states = __Cr_deque_04573::<__state_i8>::new();
        let _states = rt::guard(&raw mut states);
        let mut highest_j: isize = 0;
        let np = __Cr_distance_T_T_73_8171f::<i8>(__first, __last);
        let st = &raw mut (*(*this).__start_.get()).base.base.base;
        if !st.is_null() {
            __Cr_deque_04573::<__state_i8>::push_back___state_i8_ref(
                &raw mut states,
                &mut rt::scoped(__state_i8::new()).0,
            );
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__do_ = 0;
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__first_ = __first;
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__current_ = __first;
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__last_ = __last;
            vector_pair_usize_const_i8_ptr::__Cr_resize_usize_caa4e(
                &raw mut (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__loop_data_,
                Self::__loop_count(this) as usize,
            );
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__node_ = st;
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__flags_ = __flags;
            (*__Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states)).__at_first_ = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = __Cr_deque_04573::<__state_i8>::__Cr_back_9931f::<5>(&raw mut states);
                if !(*s).__node_.is_null() {
                    ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec)((*s).__node_, s);
                }
                match (*s).__do_ {
                    __state_i8::__end_state => 'switch: {
                        if op_and(__flags, match_not_null) != 0 && (*s).__current_ == __first {
                            __Cr_deque_04573::<__state_i8>::__Cr_pop_back_1f0a6(&raw mut states);
                            break 'switch;
                        }
                        if op_and(__flags, __full_match) != 0 && (*s).__current_ != __last {
                            __Cr_deque_04573::<__state_i8>::__Cr_pop_back_1f0a6(&raw mut states);
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff((*s).__current_, (*s).__first_) {
                            highest_j = rt::ptr_diff((*s).__current_, (*s).__first_);
                        }
                        matched = true;
                        if highest_j == np {
                            __Cr_deque_04573::<__state_i8>::__Cr_clear_ff3b8(&raw mut states);
                        } else {
                            __Cr_deque_04573::<__state_i8>::__Cr_pop_back_1f0a6(&raw mut states);
                        }
                    }
                    __state_i8::__consume_input => {}
                    __state_i8::__accept_and_consume => {
                        __Cr_deque_04573::<__state_i8>::push_front(&raw mut states, s);
                        __Cr_deque_04573::<__state_i8>::__Cr_pop_back_1f0a6(&raw mut states);
                    }
                    __state_i8::__repeat | __state_i8::__accept_but_not_consume => {}
                    __state_i8::__split => {
                        rt::local!(snext, __state_i8);
                        __state_i8::ctor(snext, s);
                        let _snext = rt::guard(snext);
                        ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec_split)((*s).__node_, true, s);
                        ((**((*snext).__node_ as *const *const __node_i8_vtable)).__exec_split)(
                            (*snext).__node_,
                            false,
                            snext,
                        );
                        __Cr_deque_04573::<__state_i8>::push_back___state_i8_ref(&raw mut states, snext);
                    }
                    __state_i8::__reject => {
                        __Cr_deque_04573::<__state_i8>::__Cr_pop_back_1f0a6(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if __Cr_deque_04573::<__state_i8>::empty(&raw const states) {
                    break;
                }
            }
            if matched {
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.first = __first;
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.second =
                    __Cr_next_T_isize_28_92ef5::<i8>(__first, highest_j);
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).matched = true;
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start_posix_subs_allocator_csub_match(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        let mut states = vector___state_i8::new();
        let _states = rt::guard(&raw mut states);
        let mut best_state = __state_i8::new();
        let _best_state = rt::guard(&raw mut best_state);
        let mut highest_j: isize = 0;
        let np = __Cr_distance_T_T_73_8171f::<i8>(__first, __last);
        let st = &raw mut (*(*this).__start_.get()).base.base.base;
        if !st.is_null() {
            let mut unmatched = sub_match::<*const i8>::__Cr_new_85752();
            unmatched.base.first = __last;
            unmatched.base.second = __last;
            unmatched.matched = false;
            vector___state_i8::push_back___state_i8_ref(&raw mut states, &mut rt::scoped(__state_i8::new()).0);
            (*vector___state_i8::back(&raw mut states)).__do_ = 0;
            (*vector___state_i8::back(&raw mut states)).__first_ = __first;
            (*vector___state_i8::back(&raw mut states)).__current_ = __first;
            (*vector___state_i8::back(&raw mut states)).__last_ = __last;
            vector_csub_match::resize_csub_match_ref(
                &raw mut (*vector___state_i8::back(&raw mut states)).__sub_matches_,
                Self::mark_count(this) as usize,
                &raw const unmatched,
            );
            vector_pair_usize_const_i8_ptr::__Cr_resize_usize_caa4e(
                &raw mut (*vector___state_i8::back(&raw mut states)).__loop_data_,
                Self::__loop_count(this) as usize,
            );
            (*vector___state_i8::back(&raw mut states)).__node_ = st;
            (*vector___state_i8::back(&raw mut states)).__flags_ = __flags;
            (*vector___state_i8::back(&raw mut states)).__at_first_ = __at_first;
            let mut matched = false;
            let mut counter: i32 = 0;
            let length = rt::ptr_diff(__last, __first) as i32;
            loop {
                counter = counter.wrapping_add(1);
                if counter % 4096 == 0 && counter / 4096 >= length {
                    __throw_regex_error();
                }
                let s = vector___state_i8::back(&raw mut states);
                if !(*s).__node_.is_null() {
                    ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec)((*s).__node_, s);
                }
                match (*s).__do_ {
                    __state_i8::__end_state => 'switch: {
                        if op_and(__flags, match_not_null) != 0 && (*s).__current_ == __first {
                            vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                            break 'switch;
                        }
                        if op_and(__flags, __full_match) != 0 && (*s).__current_ != __last {
                            vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                            break 'switch;
                        }
                        if !matched || highest_j < rt::ptr_diff((*s).__current_, (*s).__first_) {
                            highest_j = rt::ptr_diff((*s).__current_, (*s).__first_);
                            __state_i8::op_assign(&raw mut best_state, s);
                        }
                        matched = true;
                        if highest_j == np {
                            vector___state_i8::__Cr_clear_06ed8(&raw mut states);
                        } else {
                            vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                        }
                    }
                    __state_i8::__accept_and_consume | __state_i8::__repeat | __state_i8::__accept_but_not_consume => {}
                    __state_i8::__split => {
                        rt::local!(snext, __state_i8);
                        __state_i8::ctor(snext, s);
                        let _snext = rt::guard(snext);
                        ((**((*s).__node_ as *const *const __node_i8_vtable)).__exec_split)((*s).__node_, true, s);
                        ((**((*snext).__node_ as *const *const __node_i8_vtable)).__exec_split)(
                            (*snext).__node_,
                            false,
                            snext,
                        );
                        vector___state_i8::push_back___state_i8_ref(&raw mut states, snext);
                    }
                    __state_i8::__reject => {
                        vector___state_i8::__Cr_pop_back_3ad5f(&raw mut states);
                    }
                    _ => {
                        __throw_regex_error();
                    }
                }
                if vector___state_i8::empty(&raw const states) {
                    break;
                }
            }
            if matched {
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.first = __first;
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).base.second =
                    __Cr_next_T_isize_28_92ef5::<i8>(__first, highest_j);
                (*vector_csub_match::op_index(&raw mut (*__m).__matches_, 0)).matched = true;
                let mut i: u32 = 0;
                while (i as usize) < vector_csub_match::size(&raw const best_state.__sub_matches_) {
                    sub_match::<*const i8>::op_assign(
                        vector_csub_match::op_index(&raw mut (*__m).__matches_, i.wrapping_add(1) as usize),
                        vector_csub_match::op_index(&raw mut best_state.__sub_matches_, i as usize),
                    );
                    i = i.wrapping_add(1);
                }
                return true;
            }
        }
        false
    }

    pub unsafe fn __match_at_start_allocator_csub_match(
        this: *const Self,
        __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        __flags: match_flag_type,
        __at_first: bool,
    ) -> bool {
        if __get_grammar((*this).__flags_) == 512 {
            return Self::__match_at_start_ecma_allocator_csub_match(this, __first, __last, __m, __flags, __at_first);
        }
        if Self::mark_count(this) == 0 {
            return Self::__match_at_start_posix_nosubs_allocator_csub_match(
                this, __first, __last, __m, __flags, __at_first,
            );
        }
        Self::__match_at_start_posix_subs_allocator_csub_match(this, __first, __last, __m, __flags, __at_first)
    }

    pub unsafe fn __search_allocator_csub_match(
        this: *const Self,
        mut __first: *const i8,
        __last: *const i8,
        __m: *mut match_results<*const i8>,
        mut __flags: match_flag_type,
    ) -> bool {
        if op_and(__flags, match_prev_avail) != 0 {
            op_and_assign(&raw mut __flags, op_not(op_or(match_not_bol, match_not_bow)));
        }
        match_results::<*const i8>::__init(
            __m,
            1u32.wrapping_add(Self::mark_count(this)),
            __first,
            __last,
            op_and(__flags, __no_update_pos_) != 0,
        );
        if Self::__match_at_start_allocator_csub_match(
            this,
            __first,
            __last,
            __m,
            __flags,
            op_and(__flags, __no_update_pos_) == 0,
        ) {
            (*__m).__prefix_.base.second = (*match_results::<*const i8>::op_index(__m, 0)).base.first;
            (*__m).__prefix_.matched = (*__m).__prefix_.base.first != (*__m).__prefix_.base.second;
            (*__m).__suffix_.base.first = (*match_results::<*const i8>::op_index(__m, 0)).base.second;
            (*__m).__suffix_.matched = (*__m).__suffix_.base.first != (*__m).__suffix_.base.second;
            return true;
        }
        if __first != __last && op_and(__flags, match_continuous) == 0 {
            op_or_assign(&raw mut __flags, match_prev_avail);
            __first = __first.add(1);
            while __first != __last {
                vector_csub_match::assign_usize_csub_match_ref(
                    &raw mut (*__m).__matches_,
                    match_results::<*const i8>::size(__m),
                    &raw const (*__m).__unmatched_,
                );
                if Self::__match_at_start_allocator_csub_match(this, __first, __last, __m, __flags, false) {
                    (*__m).__prefix_.base.second = (*match_results::<*const i8>::op_index(__m, 0)).base.first;
                    (*__m).__prefix_.matched = (*__m).__prefix_.base.first != (*__m).__prefix_.base.second;
                    (*__m).__suffix_.base.first = (*match_results::<*const i8>::op_index(__m, 0)).base.second;
                    (*__m).__suffix_.matched = (*__m).__suffix_.base.first != (*__m).__suffix_.base.second;
                    return true;
                }
                vector_csub_match::assign_usize_csub_match_ref(
                    &raw mut (*__m).__matches_,
                    match_results::<*const i8>::size(__m),
                    &raw const (*__m).__unmatched_,
                );
                __first = __first.add(1);
            }
            vector_csub_match::assign_usize_csub_match_ref(
                &raw mut (*__m).__matches_,
                match_results::<*const i8>::size(__m),
                &raw const (*__m).__unmatched_,
            );
            if Self::__match_at_start_allocator_csub_match(this, __first, __last, __m, __flags, false) {
                (*__m).__prefix_.base.second = (*match_results::<*const i8>::op_index(__m, 0)).base.first;
                (*__m).__prefix_.matched = (*__m).__prefix_.base.first != (*__m).__prefix_.base.second;
                (*__m).__suffix_.base.first = (*match_results::<*const i8>::op_index(__m, 0)).base.second;
                (*__m).__suffix_.matched = (*__m).__suffix_.base.first != (*__m).__suffix_.base.second;
                return true;
            }
        }
        vector_csub_match::__Cr_clear_b473f(&raw mut (*__m).__matches_);
        false
    }
}

// __lookahead

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lookahead_i8_regex_traits_i8 {
    pub base: __owns_one_state_i8,
    pub __exp_: regex,
    pub __mexp_: u32,
    pub __invert_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lookahead_i8_regex_traits_i8_vtable {
    pub destroy: unsafe fn(*mut __lookahead_i8_regex_traits_i8),
    pub delete: unsafe fn(*mut __lookahead_i8_regex_traits_i8),
    pub __exec: unsafe fn(*const __lookahead_i8_regex_traits_i8, *mut __state_i8),
    pub __exec_split: unsafe fn(*const __lookahead_i8_regex_traits_i8, bool, *mut __state_i8),
}

pub static __lookahead_i8_regex_traits_i8_VTABLE: rt::Const<(rt::VTable<__lookahead_i8_regex_traits_i8_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: __lookahead_i8_regex_traits_i8_vtable {
            destroy: __lookahead_i8_regex_traits_i8::dtor,
            delete: |p0| unsafe {
                __lookahead_i8_regex_traits_i8::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            __exec: __lookahead_i8_regex_traits_i8::__exec,
            __exec_split: |p0, p1, p2| unsafe { __node_i8::__exec_split(p0 as *const __node_i8, p1, p2) },
        },
    },));

impl __lookahead_i8_regex_traits_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const __lookahead_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex::dtor(&raw mut (*this).__exp_);
        __owns_one_state_i8::dtor(this as *mut __owns_one_state_i8);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, __exp: *const regex, __invert: bool, __s: *mut __node_i8, __mexp: u32) {
        *(this as *mut __owns_one_state_i8) = __owns_one_state_i8::new(__s);
        *(this as *mut *const rt::Table) =
            &raw const __lookahead_i8_regex_traits_i8_VTABLE.0.0.slots as *const rt::Table;
        regex::ctor_regex_ref(&raw mut (*this).__exp_, __exp);
        (*this).__mexp_ = __mexp;
        (*this).__invert_ = __invert;
    }

    pub unsafe fn __exec(this: *const Self, __s: *mut __state_i8) {
        let mut m = match_results::<*const i8>::__Cr_new_2ab3a();
        let _m = rt::guard(&raw mut m);
        match_results::<*const i8>::__init(
            &raw mut m,
            1u32.wrapping_add(regex::mark_count(&raw const (*this).__exp_)),
            (*__s).__current_,
            (*__s).__last_,
            false,
        );
        let matched = regex::__match_at_start_ecma_allocator_csub_match(
            &raw const (*this).__exp_,
            (*__s).__current_,
            (*__s).__last_,
            &raw mut m,
            op_and(op_or((*__s).__flags_, match_continuous), op_not(__full_match)),
            (*__s).__at_first_ && (*__s).__current_ == (*__s).__first_,
        );
        if matched != (*this).__invert_ {
            (*__s).__do_ = __state_i8::__accept_but_not_consume;
            (*__s).__node_ = __has_one_state_i8::first_const(this as *const __has_one_state_i8);
            let mut i: u32 = 1;
            while (i as usize) < match_results::<*const i8>::size(&raw const m) {
                sub_match::<*const i8>::op_assign(
                    vector_csub_match::op_index(
                        &raw mut (*__s).__sub_matches_,
                        (*this).__mexp_.wrapping_add(i).wrapping_sub(1) as usize,
                    ),
                    vector_csub_match::op_index(&raw mut m.__matches_, i as usize),
                );
                i = i.wrapping_add(1);
            }
        } else {
            (*__s).__do_ = __state_i8::__reject;
            (*__s).__node_ = std::ptr::null::<__node_i8>();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sub_match<_BidirectionalIterator> {
    pub base: pair<_BidirectionalIterator, _BidirectionalIterator>,
    pub matched: bool,
}

impl<_BidirectionalIterator: Copy> sub_match<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        pair::<_BidirectionalIterator, _BidirectionalIterator>::__Cr_op_assign_T_137b1(
            this as *mut pair<_BidirectionalIterator, _BidirectionalIterator>,
            p1 as *const pair<_BidirectionalIterator, _BidirectionalIterator>,
        );
        (*this).matched = (*p1).matched;
        this
    }
}

impl sub_match<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn op_assign_ssub_match_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        pair_6dbd::__Cr_op_assign_T_a1b69(this as *mut pair_6dbd, p1 as *mut pair_6dbd);
        (*this).matched = (*p1).matched;
        this
    }

    #[inline]
    pub unsafe fn __Cr_new_b35bb() -> Self { Self { base: pair_6dbd::new_9d6f(), matched: false } }

    #[inline]
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *const Self) {
        if (*this).matched {
            <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
                ret,
                (*this).base.first,
                (*this).base.second,
                rt::zeroed!(allocator<i8>),
            );
        } else {
            <basic_string<i8>>::ctor(ret);
        }
    }

    #[inline]
    pub unsafe fn compare(this: *const Self, __s: *const Self) -> i32 {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        Self::str_(t_1.p(), this);
        <basic_string<i8>>::compare_string_ref(t_1.live(), {
            Self::str_(t_2.p(), __s);
            t_2.live()
        })
    }
}

impl sub_match<*const i8> {
    #[inline]
    pub unsafe fn __Cr_new_85752() -> Self {
        Self { base: pair::<*const i8, *const i8>::__Cr_new_134_c8de1(), matched: false }
    }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i8_ptr(
    __x: *const sub_match<__wrap_iter<*const i8>>,
    __y: *const sub_match<__wrap_iter<*const i8>>,
) -> bool {
    sub_match::<__wrap_iter<*const i8>>::compare(__x, __y) == 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct match_results<_BidirectionalIterator> {
    pub __matches_: __Cr_vector_a38e9<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>,
    pub __unmatched_: sub_match<_BidirectionalIterator>,
    pub __prefix_: sub_match<_BidirectionalIterator>,
    pub __suffix_: sub_match<_BidirectionalIterator>,
    pub __ready_: bool,
    pub __position_start_: _BidirectionalIterator,
}

impl<_BidirectionalIterator: Copy> rt::Destroy for match_results<_BidirectionalIterator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut match_results<_BidirectionalIterator>) {
        match_results::<_BidirectionalIterator>::dtor(this)
    }
}

impl<_BidirectionalIterator: Copy> match_results<_BidirectionalIterator> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::__Cr_dtor_6810b(&raw mut (*this).__matches_);
    }

    //    match_results(const match_results&) = default;
    //    match_results& operator=(const match_results&) = default;
    //    match_results(match_results&& __m) = default;
    //    match_results& operator=(match_results&& __m) = default;
    //    ~match_results() = default;

    #[inline]
    pub unsafe fn ready(this: *const Self) -> bool { (*this).__ready_ }

    /// size:
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::size(
            &raw const (*this).__matches_,
        )
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this call will be equivalent to calling this function with `__n >= size()`,
        // returning an empty subrange.
        rt::check!(Self::ready(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"regex:4645: libc++ Hardening assertion ready() failed: match_results::operator[]() called when not ready\n".as_ptr()));
        if __n
            < __Cr_vector_a38e9::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::size(
                &raw const (*this).__matches_,
            )
        {
            __Cr_vector_a38e9::<sub_match<_BidirectionalIterator>, allocator<sub_match<_BidirectionalIterator>>>::op_index_const(&raw const (*this).__matches_, __n)
        } else {
            &raw const (*this).__unmatched_
        }
    }

    #[inline]
    pub unsafe fn prefix(this: *const Self) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(Self::ready(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"regex:4651: libc++ Hardening assertion ready() failed: match_results::prefix() called when not ready\n".as_ptr()));
        &raw const (*this).__prefix_
    }

    #[inline]
    pub unsafe fn suffix(this: *const Self) -> *const sub_match<_BidirectionalIterator> {
        // If the match results are not ready, this will return a default-constructed empty `__suffix_`.
        rt::check!(Self::ready(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"regex:4656: libc++ Hardening assertion ready() failed: match_results::suffix() called when not ready\n".as_ptr()));
        &raw const (*this).__suffix_
    }
}

impl match_results<__wrap_iter<*const i8>> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_ssub_match::__Cr_op_assign_T_3184f(&raw mut (*this).__matches_, &raw mut (*p1).__matches_);
        sub_match::<__wrap_iter<*const i8>>::op_assign_ssub_match_ref(
            &raw mut (*this).__unmatched_,
            &raw mut (*p1).__unmatched_,
        );
        sub_match::<__wrap_iter<*const i8>>::op_assign_ssub_match_ref(
            &raw mut (*this).__prefix_,
            &raw mut (*p1).__prefix_,
        );
        sub_match::<__wrap_iter<*const i8>>::op_assign_ssub_match_ref(
            &raw mut (*this).__suffix_,
            &raw mut (*p1).__suffix_,
        );
        (*this).__ready_ = (*p1).__ready_;
        (*this).__position_start_ = (*p1).__position_start_;
        this
    }

    // construct/copy/destroy:

    #[inline]
    pub unsafe fn __Cr_new_34e7e() -> Self { Self::new_allocator_ssub_match_ref(rt::zeroed!(allocator_ssub_match)) }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn __assign_const_i8_ptr_b80f(
        this: *mut Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
        __m: *const match_results<*const i8>,
        __no_update_pos: bool,
    ) {
        let mf = (*match_results::<*const i8>::prefix(__m)).base.first;
        vector_ssub_match::__Cr_resize_usize_31058(&raw mut (*this).__matches_, match_results::<*const i8>::size(__m));
        let mut i: usize = 0;
        while i < vector_ssub_match::size(&raw const (*this).__matches_) {
            (*vector_ssub_match::op_index(&raw mut (*this).__matches_, i)).base.first = __Cr_next_T_isize_28_0b063::<i8>(
                __f,
                __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::op_index(__m, i)).base.first),
            );
            (*vector_ssub_match::op_index(&raw mut (*this).__matches_, i)).base.second = __Cr_next_T_isize_28_0b063::<i8>(
                __f,
                __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::op_index(__m, i)).base.second),
            );
            (*vector_ssub_match::op_index(&raw mut (*this).__matches_, i)).matched =
                (*match_results::<*const i8>::op_index(__m, i)).matched;
            i = i.wrapping_add(1);
        }
        (*this).__unmatched_.base.first = __l;
        (*this).__unmatched_.base.second = __l;
        (*this).__unmatched_.matched = false;
        (*this).__prefix_.base.first = __Cr_next_T_isize_28_0b063::<i8>(
            __f,
            __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::prefix(__m)).base.first),
        );
        (*this).__prefix_.base.second = __Cr_next_T_isize_28_0b063::<i8>(
            __f,
            __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::prefix(__m)).base.second),
        );
        (*this).__prefix_.matched = (*match_results::<*const i8>::prefix(__m)).matched;
        (*this).__suffix_.base.first = __Cr_next_T_isize_28_0b063::<i8>(
            __f,
            __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::suffix(__m)).base.first),
        );
        (*this).__suffix_.base.second = __Cr_next_T_isize_28_0b063::<i8>(
            __f,
            __Cr_distance_T_T_73_8171f::<i8>(mf, (*match_results::<*const i8>::suffix(__m)).base.second),
        );
        (*this).__suffix_.matched = (*match_results::<*const i8>::suffix(__m)).matched;
        if !__no_update_pos {
            (*this).__position_start_ = (*this).__prefix_.base.first;
        }
        (*this).__ready_ = match_results::<*const i8>::ready(__m);
    }

    pub unsafe fn new_allocator_ssub_match_ref(__a: allocator_ssub_match) -> Self {
        Self {
            __matches_: vector_ssub_match::__Cr_new_T_2920b(__a),
            __unmatched_: sub_match::<__wrap_iter<*const i8>>::__Cr_new_b35bb(),
            __prefix_: sub_match::<__wrap_iter<*const i8>>::__Cr_new_b35bb(),
            __suffix_: sub_match::<__wrap_iter<*const i8>>::__Cr_new_b35bb(),
            __ready_: false,
            __position_start_: __wrap_iter::<*const i8>::new(),
        }
    }

    /// format:
    pub unsafe fn format_back_insert_iterator_string(
        this: *const Self,
        mut __output_iter: back_insert_iterator<basic_string<i8>>,
        mut __fmt_first: *const i8,
        __fmt_last: *const i8,
        __flags: match_flag_type,
    ) -> back_insert_iterator<basic_string<i8>> {
        // Note: this duplicates a check in `vector::operator[]` but provides a better error message.
        rt::check!(Self::ready(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"regex:4778: libc++ Hardening assertion ready() failed: match_results::format() called when not ready\n".as_ptr()));
        if op_and(__flags, format_sed) != 0 {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'&' {
                    __output_iter = copy_ab45(
                        (*vector_ssub_match::op_index_const(&raw const (*this).__matches_, 0)).base.first,
                        (*vector_ssub_match::op_index_const(&raw const (*this).__matches_, 0)).base.second,
                        __output_iter,
                    );
                } else if *__fmt_first == 92 && __fmt_first.add(1) != __fmt_last {
                    __fmt_first = __fmt_first.add(1);
                    if b'0' as i8 <= *__fmt_first && *__fmt_first <= b'9' as i8 {
                        let i = (*__fmt_first as i32).wrapping_sub(b'0' as i32) as usize;
                        __output_iter = copy_ab45(
                            (*Self::op_index(this, i)).base.first,
                            (*Self::op_index(this, i)).base.second,
                            __output_iter,
                        );
                    } else {
                        back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                            back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __output_iter),
                            *__fmt_first,
                        );
                    }
                } else {
                    back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                        back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __output_iter),
                        *__fmt_first,
                    );
                }
                __fmt_first = __fmt_first.add(1);
            }
        } else {
            while __fmt_first != __fmt_last {
                if *__fmt_first as u8 == b'$' && __fmt_first.add(1) != __fmt_last {
                    match *__fmt_first.add(1) as u8 {
                        b'$' => {
                            __fmt_first = __fmt_first.add(1);
                            back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                                back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __output_iter),
                                *__fmt_first,
                            );
                        }
                        b'&' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter = copy_ab45(
                                (*vector_ssub_match::op_index_const(&raw const (*this).__matches_, 0)).base.first,
                                (*vector_ssub_match::op_index_const(&raw const (*this).__matches_, 0)).base.second,
                                __output_iter,
                            );
                        }
                        b'`' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter =
                                copy_ab45((*this).__prefix_.base.first, (*this).__prefix_.base.second, __output_iter);
                        }
                        b'\'' => {
                            __fmt_first = __fmt_first.add(1);
                            __output_iter =
                                copy_ab45((*this).__suffix_.base.first, (*this).__suffix_.base.second, __output_iter);
                        }
                        _ => {
                            if b'0' as i8 <= *__fmt_first.add(1) && *__fmt_first.add(1) <= b'9' as i8 {
                                __fmt_first = __fmt_first.add(1);
                                let mut idx = (*__fmt_first as i32).wrapping_sub(b'0' as i32) as usize;
                                if __fmt_first.add(1) != __fmt_last
                                    && b'0' as i8 <= *__fmt_first.add(1)
                                    && *__fmt_first.add(1) <= b'9' as i8
                                {
                                    __fmt_first = __fmt_first.add(1);
                                    if idx >= usize::MAX / 10 {
                                        __throw_regex_error();
                                    }
                                    idx = 10usize
                                        .wrapping_mul(idx)
                                        .wrapping_add(*__fmt_first as usize)
                                        .wrapping_sub(b'0' as usize);
                                }
                                __output_iter = copy_ab45(
                                    (*Self::op_index(this, idx)).base.first,
                                    (*Self::op_index(this, idx)).base.second,
                                    __output_iter,
                                );
                            } else {
                                back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                                    back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __output_iter),
                                    *__fmt_first,
                                );
                            }
                        }
                    }
                } else {
                    back_insert_iterator::<basic_string<i8>>::__Cr_op_assign_i8_ref_99c2d(
                        back_insert_iterator::<basic_string<i8>>::op_deref(&raw mut __output_iter),
                        *__fmt_first,
                    );
                }
                __fmt_first = __fmt_first.add(1);
            }
        }
        __output_iter
    }
}

impl match_results<*const i8> {
    #[inline]
    pub unsafe fn __Cr_new_2ab3a() -> Self {
        Self::new_allocator_csub_match_ref(rt::zeroed!(allocator<sub_match<*const i8>>))
    }

    pub unsafe fn new_allocator_csub_match_ref(__a: allocator<sub_match<*const i8>>) -> Self {
        Self {
            __matches_: vector_csub_match::__Cr_new_T_2920b(__a),
            __unmatched_: sub_match::<*const i8>::__Cr_new_85752(),
            __prefix_: sub_match::<*const i8>::__Cr_new_85752(),
            __suffix_: sub_match::<*const i8>::__Cr_new_85752(),
            __ready_: false,
            __position_start_: std::ptr::null::<i8>(),
        }
    }

    pub unsafe fn __init(this: *mut Self, __s: u32, __f: *const i8, __l: *const i8, __no_update_pos: bool) {
        (*this).__unmatched_.base.first = __l;
        (*this).__unmatched_.base.second = __l;
        (*this).__unmatched_.matched = false;
        vector_csub_match::assign_usize_csub_match_ref(
            &raw mut (*this).__matches_,
            __s as usize,
            &raw const (*this).__unmatched_,
        );
        (*this).__prefix_.base.first = __f;
        (*this).__prefix_.base.second = __f;
        (*this).__prefix_.matched = false;
        sub_match::<*const i8>::op_assign(&raw mut (*this).__suffix_, &raw const (*this).__unmatched_);
        if !__no_update_pos {
            (*this).__position_start_ = (*this).__prefix_.base.first;
        }
        (*this).__ready_ = true;
    }
}

#[inline]
pub unsafe fn regex_search_const_i8_ptr_6653(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __m: *mut match_results<__wrap_iter<*const i8>>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut mc = match_results::<*const i8>::__Cr_new_2ab3a();
    let _mc = rt::guard(&raw mut mc);
    let r = regex::__search_allocator_csub_match(
        __e,
        __to_address::<*const i8>(__first),
        __to_address::<*const i8>(__last),
        &raw mut mc,
        __flags,
    );
    match_results::<__wrap_iter<*const i8>>::__assign_const_i8_ptr_b80f(
        __m,
        __first,
        __last,
        &raw const mc,
        op_and(__flags, __no_update_pos_) != 0,
    );
    r
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct sregex_iterator {
    pub __begin_: __wrap_iter<*const i8>,
    pub __end_: __wrap_iter<*const i8>,
    pub __pregex_: *const regex,
    pub __flags_: match_flag_type,
    pub __match_: match_results<__wrap_iter<*const i8>>,
}

impl rt::Destroy for sregex_iterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut sregex_iterator) { sregex_iterator::dtor(this) }
}

impl sregex_iterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { match_results::<__wrap_iter<*const i8>>::dtor(&raw mut (*this).__match_); }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const match_results<__wrap_iter<*const i8>> {
        &raw const (*this).__match_
    }

    pub unsafe fn ctor(this: *mut Self) {
        (*this).__begin_ = __wrap_iter::<*const i8>::new();
        (*this).__end_ = __wrap_iter::<*const i8>::new();
        (*this).__pregex_ = std::ptr::null::<regex>();
        (*this).__flags_ = 0;
        (*this).__match_ = match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e();
    }

    pub unsafe fn ctor___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __a: __wrap_iter<*const i8>,
        __b: __wrap_iter<*const i8>,
        __re: *const regex,
        __m: match_flag_type,
    ) {
        (*this).__begin_ = __a;
        (*this).__end_ = __b;
        (*this).__pregex_ = __re;
        (*this).__flags_ = __m;
        (*this).__match_ = match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e();
        regex_search_const_i8_ptr_6653(
            (*this).__begin_,
            (*this).__end_,
            &raw mut (*this).__match_,
            (*this).__pregex_,
            (*this).__flags_,
        );
    }

    pub unsafe fn op_eq(this: *const Self, __x: *const Self) -> bool {
        if match_results::<__wrap_iter<*const i8>>::empty(&raw const (*this).__match_)
            && match_results::<__wrap_iter<*const i8>>::empty(&raw const (*__x).__match_)
        {
            return true;
        }
        if match_results::<__wrap_iter<*const i8>>::empty(&raw const (*this).__match_)
            || match_results::<__wrap_iter<*const i8>>::empty(&raw const (*__x).__match_)
        {
            return false;
        }
        __Cr_op_eq_T_T_1f82b::<i8>((*this).__begin_, (*__x).__begin_)
            && __Cr_op_eq_T_T_1f82b::<i8>((*this).__end_, (*__x).__end_)
            && (*this).__pregex_ == (*__x).__pregex_
            && (*this).__flags_ == (*__x).__flags_
            && op_eq___wrap_iter_const_i8_ptr(
                match_results::<__wrap_iter<*const i8>>::op_index(&raw const (*this).__match_, 0),
                match_results::<__wrap_iter<*const i8>>::op_index(&raw const (*__x).__match_, 0),
            )
    }

    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        op_or_assign(&raw mut (*this).__flags_, __no_update_pos_);
        let mut start =
            (*match_results::<__wrap_iter<*const i8>>::op_index(&raw const (*this).__match_, 0)).base.second;
        let prefix_start = start;
        if __Cr_op_eq_T_T_1f82b::<i8>(
            (*match_results::<__wrap_iter<*const i8>>::op_index(&raw const (*this).__match_, 0)).base.first,
            (*match_results::<__wrap_iter<*const i8>>::op_index(&raw const (*this).__match_, 0)).base.second,
        ) {
            if __Cr_op_eq_T_T_1f82b::<i8>(start, (*this).__end_) {
                match_results::<__wrap_iter<*const i8>>::op_assign(
                    &raw mut (*this).__match_,
                    &mut rt::scoped(match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e()).0,
                );
                return this;
            } else if regex_search_const_i8_ptr_6653(
                start,
                (*this).__end_,
                &raw mut (*this).__match_,
                (*this).__pregex_,
                op_or(op_or((*this).__flags_, match_not_null), match_continuous),
            ) {
                return this;
            } else {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut start);
            }
        }
        op_or_assign(&raw mut (*this).__flags_, match_prev_avail);
        if !regex_search_const_i8_ptr_6653(
            start,
            (*this).__end_,
            &raw mut (*this).__match_,
            (*this).__pregex_,
            (*this).__flags_,
        ) {
            match_results::<__wrap_iter<*const i8>>::op_assign(
                &raw mut (*this).__match_,
                &mut rt::scoped(match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e()).0,
            );
        } else {
            // The Standard mandates that if `regex_search` returns true ([re.regiter.incr]), "`match.prefix().first` shall be
            // equal to the previous value of `match[0].second`... It is unspecified how the implementation makes these
            // adjustments." The adjustment is necessary if we incremented `__start` above (the branch that deals with
            // zero-length matches).
            let prefix = &raw mut (*this).__match_.__prefix_;
            (*prefix).base.first = prefix_start;
            (*prefix).matched = !__Cr_op_eq_T_T_1f82b::<i8>((*prefix).base.first, (*prefix).base.second);
        }
        this
    }
}

// regex_replace

pub unsafe fn regex_replace_2de1(
    mut __output_iter: back_insert_iterator<basic_string<i8>>,
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __e: *const regex,
    __fmt: *const i8,
    __flags: match_flag_type,
) -> back_insert_iterator<basic_string<i8>> {
    rt::local!(i, sregex_iterator);
    sregex_iterator::ctor___wrap_iter_const_i8_ptr(i, __first, __last, __e, __flags);
    let _i = rt::guard(i);
    rt::local!(eof, sregex_iterator);
    sregex_iterator::ctor(eof);
    let _eof = rt::guard(eof);
    if sregex_iterator::op_eq(i, eof) {
        if op_and(__flags, format_no_copy) == 0 {
            __output_iter = copy_ab45(__first, __last, __output_iter);
        }
    } else {
        let mut lm = sub_match::<__wrap_iter<*const i8>>::__Cr_new_b35bb();
        let len = char_traits_i8::__Cr_length_i8_ptr_e0c70(__fmt);
        while !sregex_iterator::op_eq(i, eof) {
            if op_and(__flags, format_no_copy) == 0 {
                __output_iter = copy_ab45(
                    (*match_results::<__wrap_iter<*const i8>>::prefix(sregex_iterator::op_arrow(i))).base.first,
                    (*match_results::<__wrap_iter<*const i8>>::prefix(sregex_iterator::op_arrow(i))).base.second,
                    __output_iter,
                );
            }
            __output_iter = match_results::<__wrap_iter<*const i8>>::format_back_insert_iterator_string(
                sregex_iterator::op_arrow(i),
                __output_iter,
                __fmt,
                __fmt.add(len),
                __flags,
            );
            sub_match::<__wrap_iter<*const i8>>::op_assign(
                &raw mut lm,
                match_results::<__wrap_iter<*const i8>>::suffix(sregex_iterator::op_arrow(i)),
            );
            if op_and(__flags, format_first_only) != 0 {
                break;
            }
            sregex_iterator::op_inc(i);
        }
        if op_and(__flags, format_no_copy) == 0 {
            __output_iter = copy_ab45(lm.base.first, lm.base.second, __output_iter);
        }
    }
    __output_iter
}

#[inline]
pub unsafe fn regex_replace_regex_traits_i8_febd(
    ret: *mut basic_string<i8>,
    __s: *const basic_string<i8>,
    __e: *const regex,
    __fmt: *const i8,
    __flags: match_flag_type,
) {
    <basic_string<i8>>::ctor(ret);
    let _r = rt::guard(ret);
    regex_replace_2de1(
        back_inserter::<basic_string<i8>>(ret),
        <basic_string<i8>>::__Cr_begin_const_a7072(__s),
        <basic_string<i8>>::__Cr_end_const_83253(__s),
        __e,
        __fmt,
        __flags,
    );
    core::mem::forget(_r);
}
