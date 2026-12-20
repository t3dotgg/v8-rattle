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

use crate::imports::assign_locale;
use crate::lib::algorithm::search;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, next};
use crate::lib::locale_dir::ctype_base;
use crate::lib::memory::shared_ptr;
use crate::lib::regex::{
    ECMA_SCRIPT, FULL_MATCH, MATCH_CONTINUOUS, __bracket_expression, __empty_state, __get_grammar, __owns_one_state,
    __throw_regex_error, basic_regex, bitand, bitor_assign, bitor_match_flag_type, match_flag_type, match_results,
    regex_traits, syntax_option_type,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorCsubMatch;
use crate::src::copies::lib::algorithm::find_str___wrap_iter;

impl regex_traits {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        assign_locale(&raw mut (*this).__loc, &raw const (*p1).__loc);
        (*this).__ct = (*p1).__ct;
        (*this).__col = (*p1).__col;
        this
    }
}

impl basic_regex {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        regex_traits::assign_move(&raw mut (*this).__traits, &raw mut (*p1).__traits);
        (*this).__flags = (*p1).__flags;
        (*this).__marked_count = (*p1).__marked_count;
        (*this).__loop_count = (*p1).__loop_count;
        (*this).__open_count = (*p1).__open_count;
        <shared_ptr<__empty_state>>::assign_move(&raw mut (*this).__start, &raw mut (*p1).__start);
        (*this).__end = (*p1).__end;
        this
    }

    ///     basic_regex(const basic_regex&) = default;
    ///     basic_regex(basic_regex&&) = default;
    #[inline]
    pub unsafe fn construct_with_p_string(this: *mut Self, __p: *const basic_string<i8>, __f: syntax_option_type) {
        regex_traits::construct(&raw mut (*this).__traits);
        (*this).__flags = __f;
        (*this).__marked_count = 0;
        (*this).__loop_count = 0;
        (*this).__open_count = 0;
        (*this).__start = <shared_ptr<__empty_state>>::new();
        (*this).__end = std::ptr::null_mut::<__owns_one_state>();
        Self::__init_str___wrap_iter(this, <basic_string<i8>>::begin_const(__p), <basic_string<i8>>::end_const(__p));
    }

    pub unsafe fn __init_str___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        if __get_grammar((*this).__flags) == 0 {
            bitor_assign(&raw mut (*this).__flags, ECMA_SCRIPT);
        }
        let temp = Self::__parse::<__wrap_iter<*const i8>>(this, __first, __last);
        if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse_basic_reg_exp_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            if *__first.deref() as u8 == b'^' {
                Self::__push_l_anchor(this);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __first = Self::__parse_re_expression_str___wrap_iter(this, __first, __last);
                if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                    let temp = next::<__wrap_iter<*const i8>>(__first, 1);
                    if eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *__first.deref() as u8 == b'$' {
                        Self::__push_r_anchor(this);
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    }
                }
            }
            if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_extended_reg_exp_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end;
        let mut temp = Self::__parse_ere_branch_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            __throw_regex_error();
        }
        __first = temp;
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() as u8 == b'|' {
            let sb = (*this).__end;
            temp = Self::__parse_ere_branch_str___wrap_iter(
                this,
                *__wrap_iter::<*const i8>::inc(&raw mut __first),
                __last,
            );
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                __throw_regex_error();
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ere_branch_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ere_expression_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = Self::__parse_ere_expression_str___wrap_iter(this, __first, __last);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ere_expression_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let e = (*this).__end;
        let mexp_begin = (*this).__marked_count;
        let mut temp = Self::__parse_one_char_or_coll_elem_ere_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) && !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
            match *temp.deref() as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                }
                b'(' => {
                    Self::__push_begin_marked_subexpression(this);
                    let temp_count = (*this).__marked_count;
                    (*this).__open_count = (*this).__open_count.wrapping_add(1);
                    temp = Self::__parse_extended_reg_exp_str___wrap_iter(
                        this,
                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                        __last,
                    );
                    if eq_wrap_iter_wrap_iter::<i8>(temp, __last) || *temp.deref() as u8 != b')' {
                        __throw_regex_error();
                    }
                    Self::__push_end_marked_subexpression(this, temp_count);
                    (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                }
                _ => {}
            }
        }
        if !eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            temp = Self::__parse_ere_dupl_symbol_str___wrap_iter(
                this,
                temp,
                __last,
                e,
                mexp_begin.wrapping_add(1),
                (*this).__marked_count.wrapping_add(1),
            );
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_re_expression_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        loop {
            let temp = Self::__parse_simple_re_str___wrap_iter(this, __first, __last);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_re_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let e = (*this).__end;
            let mexp_begin = (*this).__marked_count;
            let temp = Self::__parse_nondupl_re_str___wrap_iter(this, __first, __last);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                __first = Self::__parse_re_dupl_symbol_str___wrap_iter(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count.wrapping_add(1),
                );
            }
        }
        __first
    }

    pub unsafe fn __parse_nondupl_re_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = __first;
        __first = Self::__parse_one_char_or_coll_elem_re_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            temp = Self::__parse_back_open_paren_str___wrap_iter(this, __first, __last);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                Self::__push_begin_marked_subexpression(this);
                let temp_count = (*this).__marked_count;
                __first = Self::__parse_re_expression_str___wrap_iter(this, temp, __last);
                temp = Self::__parse_back_close_paren_str___wrap_iter(this, __first, __last);
                if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                    __throw_regex_error();
                }
                Self::__push_end_marked_subexpression(this, temp_count);
                __first = temp;
            } else {
                __first = Self::__parse_backref_str___wrap_iter(this, __first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_re_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ord_char_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            temp = Self::__parse_quoted_char_str___wrap_iter(this, __first, __last);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *temp.deref() as u8 == b'.' {
                    Self::__push_match_any(this);
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                } else {
                    temp = Self::__parse_bracket_expression_str___wrap_iter(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ere_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ord_char_ere_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            temp = Self::__parse_quoted_char_ere_str___wrap_iter(this, __first, __last);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *temp.deref() as u8 == b'.' {
                    Self::__push_match_any(this);
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                } else {
                    temp = Self::__parse_bracket_expression_str___wrap_iter(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_back_open_paren_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'(' {
                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_paren_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b')' {
                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_open_brace_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'{' {
                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_brace_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'}' {
                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_backref_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last)
                && *__first.deref() == 92
                && Self::__test_back_ref(this, *temp.deref())
            {
                __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
            }
        }
        __first
    }

    pub unsafe fn __parse_ord_char_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *__first.deref() as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first.deref() as u8 == b'.' || *__first.deref() == 92 || *__first.deref() as u8 == b'[' {
                return __first;
            }
            Self::__push_char(this, *__first.deref());
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        __first
    }

    pub unsafe fn __parse_ord_char_ere_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            match *__first.deref() as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if (*this).__open_count == 0 {
                        Self::__push_char(this, *__first.deref());
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    }
                }
                _ => {
                    Self::__push_char(this, *__first.deref());
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 {
                    match *temp.deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            Self::__push_char(this, *temp.deref());
                            __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                        }
                        _ => {}
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_ere_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                if *__first.deref() == 92 {
                    match *temp.deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            Self::__push_char(this, *temp.deref());
                            __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                        }
                        _ => {
                            if __get_grammar((*this).__flags) == 64 {
                                __first = Self::__parse_awk_escape_str___wrap_iter(
                                    this,
                                    *__wrap_iter::<*const i8>::inc(&raw mut __first),
                                    __last,
                                    std::ptr::null_mut::<basic_string<i8>>(),
                                );
                            } else if Self::__test_back_ref(this, *temp.deref()) {
                                __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                            }
                        }
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_re_dupl_symbol_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            if *__first.deref() as u8 == b'*' {
                Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            } else {
                let mut temp = Self::__parse_back_open_brace_str___wrap_iter(this, __first, __last);
                if !eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = Self::__parse_dup_count_str___wrap_iter(this, __first, __last, &raw mut min);
                    if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    if *__first.deref() as u8 != b',' {
                        temp = Self::__parse_back_close_brace_str___wrap_iter(this, __first, __last);
                        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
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
                        __wrap_iter::<*const i8>::inc(&raw mut __first); // consume ','
                        let mut max: i32 = -1;
                        __first = Self::__parse_dup_count_str___wrap_iter(this, __first, __last, &raw mut max);
                        temp = Self::__parse_back_close_brace_str___wrap_iter(this, __first, __last);
                        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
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

    pub unsafe fn __parse_ere_dupl_symbol_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __s: *mut __owns_one_state,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let grammar = __get_grammar((*this).__flags);
            match *__first.deref() as u8 {
                b'*' => {
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if grammar == 512
                        && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                        && *__first.deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                        Self::__push_nongreedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if grammar == 512
                        && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                        && *__first.deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                        Self::__push_nongreedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if grammar == 512
                        && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                        && *__first.deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    let mut temp = Self::__parse_dup_count_str___wrap_iter(
                        this,
                        *__wrap_iter::<*const i8>::inc(&raw mut __first),
                        __last,
                        &raw mut min,
                    );
                    if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    match *__first.deref() as u8 {
                        b'}' => {
                            __wrap_iter::<*const i8>::inc(&raw mut __first);
                            if grammar == 512
                                && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                                && *__first.deref() as u8 == b'?'
                            {
                                __wrap_iter::<*const i8>::inc(&raw mut __first);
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
                            __wrap_iter::<*const i8>::inc(&raw mut __first);
                            if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                                __throw_regex_error();
                            }
                            if *__first.deref() as u8 == b'}' {
                                __wrap_iter::<*const i8>::inc(&raw mut __first);
                                if grammar == 512
                                    && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                                    && *__first.deref() as u8 == b'?'
                                {
                                    __wrap_iter::<*const i8>::inc(&raw mut __first);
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
                                temp = Self::__parse_dup_count_str___wrap_iter(this, __first, __last, &raw mut max);
                                if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                                    __throw_regex_error();
                                }
                                __first = temp;
                                if eq_wrap_iter_wrap_iter::<i8>(__first, __last) || *__first.deref() as u8 != b'}' {
                                    __throw_regex_error();
                                }
                                __wrap_iter::<*const i8>::inc(&raw mut __first);
                                if max < min {
                                    __throw_regex_error();
                                }
                                if grammar == 512
                                    && !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                                    && *__first.deref() as u8 == b'?'
                                {
                                    __wrap_iter::<*const i8>::inc(&raw mut __first);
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

    pub unsafe fn __parse_bracket_expression_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() as u8 == b'[' {
            __wrap_iter::<*const i8>::inc(&raw mut __first);
            if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __throw_regex_error();
            }
            let mut negate = false;
            if *__first.deref() as u8 == b'^' {
                __wrap_iter::<*const i8>::inc(&raw mut __first);
                negate = true;
            }
            let ml = Self::__start_matching_list(this, negate);
            // __ml owned by *this
            if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __throw_regex_error();
            }
            if __get_grammar((*this).__flags) != 512 && *__first.deref() as u8 == b']' {
                __bracket_expression::__add_char(ml, b']' as i8);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            __first = Self::__parse_follow_list_str___wrap_iter(this, __first, __last, ml);
            if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __throw_regex_error();
            }
            if *__first.deref() as u8 == b'-' {
                __bracket_expression::__add_char(ml, b'-' as i8);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            if eq_wrap_iter_wrap_iter::<i8>(__first, __last) || *__first.deref() as u8 != b']' {
                __throw_regex_error();
            }
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        __first
    }

    pub unsafe fn __parse_follow_list_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            loop {
                let temp = Self::__parse_expression_term_str___wrap_iter(this, __first, __last, __ml);
                if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() as u8 != b']' {
            let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
            rt::object!(basic_string<i8>, start_range = <basic_string<i8>>::construct());
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *__first.deref() as u8 == b'[' {
                if *temp.deref() as u8 == b'=' {
                    return Self::__parse_equivalence_class_str___wrap_iter(
                        this,
                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                        __last,
                        __ml,
                    );
                } else if *temp.deref() as u8 == b':' {
                    return Self::__parse_character_class_str___wrap_iter(
                        this,
                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                        __last,
                        __ml,
                    );
                } else if *temp.deref() as u8 == b'.' {
                    __first = Self::__parse_collating_symbol_str___wrap_iter(
                        this,
                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                        __last,
                        start_range,
                    );
                }
            }
            let grammar = __get_grammar((*this).__flags);
            if <basic_string<i8>>::empty(start_range) {
                if (grammar == 512 || grammar == 64) && *__first.deref() == 92 {
                    if grammar == 512 {
                        __first = Self::__parse_class_escape_str___wrap_iter(
                            this,
                            *__wrap_iter::<*const i8>::inc(&raw mut __first),
                            __last,
                            start_range,
                            __ml,
                        );
                    } else {
                        __first = Self::__parse_awk_escape_str___wrap_iter(
                            this,
                            *__wrap_iter::<*const i8>::inc(&raw mut __first),
                            __last,
                            start_range,
                        );
                    }
                } else {
                    <basic_string<i8>>::assign_c(start_range, *__first.deref());
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
            }
            if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() as u8 != b']' {
                temp = next::<__wrap_iter<*const i8>>(__first, 1);
                if !eq_wrap_iter_wrap_iter::<i8>(temp, __last)
                    && *__first.deref() as u8 == b'-'
                    && *temp.deref() as u8 != b']'
                {
                    // parse a range
                    rt::object!(basic_string<i8>, end_range = <basic_string<i8>>::construct());
                    __first = temp;
                    __wrap_iter::<*const i8>::inc(&raw mut temp);
                    if !eq_wrap_iter_wrap_iter::<i8>(temp, __last)
                        && *__first.deref() as u8 == b'['
                        && *temp.deref() as u8 == b'.'
                    {
                        __first = Self::__parse_collating_symbol_str___wrap_iter(
                            this,
                            *__wrap_iter::<*const i8>::inc(&raw mut temp),
                            __last,
                            end_range,
                        );
                    } else if (grammar == 512 || grammar == 64) && *__first.deref() == 92 {
                        if grammar == 512 {
                            __first = Self::__parse_class_escape_str___wrap_iter(
                                this,
                                *__wrap_iter::<*const i8>::inc(&raw mut __first),
                                __last,
                                end_range,
                                __ml,
                            );
                        } else {
                            __first = Self::__parse_awk_escape_str___wrap_iter(
                                this,
                                *__wrap_iter::<*const i8>::inc(&raw mut __first),
                                __last,
                                end_range,
                            );
                        }
                    } else {
                        <basic_string<i8>>::assign_c(end_range, *__first.deref());
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::construct_move(t.p(), start_range);
                        __bracket_expression::__add_range(__ml, t.live(), {
                            <basic_string<i8>>::construct_move(t_2.p(), end_range);
                            t_2.live()
                        });
                    }
                } else if !<basic_string<i8>>::empty(start_range) {
                    if <basic_string<i8>>::size(start_range) == 1 {
                        __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(start_range, 0));
                    } else {
                        __bracket_expression::__add_digraph(
                            __ml,
                            *<basic_string<i8>>::index_mut(start_range, 0),
                            *<basic_string<i8>>::index_mut(start_range, 1),
                        );
                    }
                }
            } else if !<basic_string<i8>>::empty(start_range) {
                if <basic_string<i8>>::size(start_range) == 1 {
                    __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(start_range, 0));
                } else {
                    __bracket_expression::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::index_mut(start_range, 0),
                        *<basic_string<i8>>::index_mut(start_range, 1),
                    );
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_class_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
        __ml: *mut __bracket_expression,
    ) -> __wrap_iter<*const i8> {
        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            __throw_regex_error();
        }
        match *__first.deref() as u8 {
            0 => {
                <basic_string<i8>>::assign_c(__str, *__first.deref());
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'b' => {
                <basic_string<i8>>::assign_c(__str, 8);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'd' => {
                __bracket_expression::__add_class(__ml, ctype_base::DIGIT);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'D' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::DIGIT);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b's' => {
                __bracket_expression::__add_class(__ml, ctype_base::SPACE);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'S' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::SPACE);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'w' => {
                __bracket_expression::__add_class(__ml, ctype_base::ALNUM);
                __bracket_expression::__add_char(__ml, b'_' as i8);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'W' => {
                __bracket_expression::__add_neg_class(__ml, ctype_base::ALNUM);
                __bracket_expression::__add_neg_char(__ml, b'_' as i8);
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            _ => {}
        }
        __first = Self::__parse_character_escape_str___wrap_iter(this, __first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            __throw_regex_error();
        }
        match *__first.deref() as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, *__first.deref());
                } else {
                    Self::__push_char(this, *__first.deref());
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'a' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 7);
                } else {
                    Self::__push_char(this, 7);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'b' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 8);
                } else {
                    Self::__push_char(this, 8);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'f' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xC);
                } else {
                    Self::__push_char(this, 0xC);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'n' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xA);
                } else {
                    Self::__push_char(this, 0xA);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'r' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xD);
                } else {
                    Self::__push_char(this, 0xD);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b't' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 9);
                } else {
                    Self::__push_char(this, 9);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            b'v' => {
                if !__str.is_null() {
                    <basic_string<i8>>::assign_c(__str, 0xB);
                } else {
                    Self::__push_char(this, 0xB);
                }
                return *__wrap_iter::<*const i8>::inc(&raw mut __first);
            }
            _ => {}
        }
        if b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8 {
            let mut val = (*__first.deref() as u32).wrapping_sub(b'0' as u32);
            if !eq_wrap_iter_wrap_iter::<i8>(*__wrap_iter::<*const i8>::inc(&raw mut __first), __last)
                && (b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8)
            {
                val = 8u32.wrapping_mul(val).wrapping_add(*__first.deref() as u32).wrapping_sub(b'0' as u32);
                if !eq_wrap_iter_wrap_iter::<i8>(*__wrap_iter::<*const i8>::inc(&raw mut __first), __last)
                    && (b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8)
                {
                    val = 8u32
                        .wrapping_mul(val)
                        .wrapping_add(*__wrap_iter::<*const i8>::post_inc(&raw mut __first, 0).deref() as u32)
                        .wrapping_sub(b'0' as u32);
                }
            }
            if !__str.is_null() {
                <basic_string<i8>>::assign_c(__str, val as i8);
            } else {
                Self::__push_char(this, val as i8);
            }
        } else {
            __throw_regex_error();
        }
        __first
    }

    pub unsafe fn __parse_equivalence_class_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression,
    ) -> __wrap_iter<*const i8> {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search::<__wrap_iter<*const i8>, *mut i8>(
            __first,
            __last,
            &raw mut equal_close as *mut i8,
            (&raw mut equal_close as *mut i8).add(2),
        );
        if eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        let mut collate_name = rt::room!(basic_string<i8>);
        regex_traits::lookup_collatename::<__wrap_iter<*const i8>>(
            &raw mut collate_name,
            &raw const (*this).__traits,
            __first,
            temp,
        );
        let _collate_name = rt::guard(&raw mut collate_name);
        if <basic_string<i8>>::empty(&raw const collate_name) {
            __throw_regex_error();
        }
        let mut equiv_name = rt::room!(basic_string<i8>);
        regex_traits::transform_primary::<__wrap_iter<*mut i8>, ()>(
            &raw mut equiv_name,
            &raw const (*this).__traits,
            <basic_string<i8>>::begin(&raw mut collate_name),
            <basic_string<i8>>::end(&raw mut collate_name),
        );
        let _equiv_name = rt::guard(&raw mut equiv_name);
        if !<basic_string<i8>>::empty(&raw const equiv_name) {
            __bracket_expression::__add_equivalence(__ml, &raw const equiv_name);
        } else {
            match <basic_string<i8>>::size(&raw const collate_name) {
                1 => {
                    __bracket_expression::__add_char(__ml, *<basic_string<i8>>::index_mut(&raw mut collate_name, 0));
                }
                2 => {
                    __bracket_expression::__add_digraph(
                        __ml,
                        *<basic_string<i8>>::index_mut(&raw mut collate_name, 0),
                        *<basic_string<i8>>::index_mut(&raw mut collate_name, 1),
                    );
                }
                _ => {
                    __throw_regex_error();
                }
            }
        }
        __first = next::<__wrap_iter<*const i8>>(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression,
    ) -> __wrap_iter<*const i8> {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search::<__wrap_iter<*const i8>, *mut i8>(
            __first,
            __last,
            &raw mut colon_close as *mut i8,
            (&raw mut colon_close as *mut i8).add(2),
        );
        if eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = regex_traits::lookup_classname::<__wrap_iter<*const i8>>(
            &raw const (*this).__traits,
            __first,
            temp,
            bitand((*this).__flags, 1) != 0,
        );
        if class_type == 0 {
            __throw_regex_error();
        }
        __bracket_expression::__add_class(__ml, class_type);
        __first = next::<__wrap_iter<*const i8>>(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __col_sym: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search::<__wrap_iter<*const i8>, *mut i8>(
            __first,
            __last,
            &raw mut dot_close as *mut i8,
            (&raw mut dot_close as *mut i8).add(2),
        );
        if eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::temp!(t, basic_string<i8>);
            regex_traits::lookup_collatename::<__wrap_iter<*const i8>>(
                t.p(),
                &raw const (*this).__traits,
                __first,
                temp,
            );
            <basic_string<i8>>::assign_move(__col_sym, t.live());
        }
        match <basic_string<i8>>::size(__col_sym) {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = next::<__wrap_iter<*const i8>>(temp, 2);
        __first
    }

    pub unsafe fn __parse_dup_count_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __c: *mut i32,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut val = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 10);
            if val != -1 {
                *__c = val;
                __wrap_iter::<*const i8>::inc(&raw mut __first);
                while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && {
                    val = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c = (*__c).wrapping_mul(10);
                    *__c = (*__c).wrapping_add(val);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end;
        let mut temp = Self::__parse_alternative_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            Self::__push_empty(this);
        }
        __first = temp;
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() as u8 == b'|' {
            let sb = (*this).__end;
            temp = Self::__parse_alternative_str___wrap_iter(
                this,
                *__wrap_iter::<*const i8>::inc(&raw mut __first),
                __last,
            );
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        loop {
            let temp = Self::__parse_term_str___wrap_iter(this, __first, __last);
            if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_assertion_str___wrap_iter(this, __first, __last);
        if eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
            let e = (*this).__end;
            let mexp_begin = (*this).__marked_count;
            temp = Self::__parse_atom_str___wrap_iter(this, __first, __last);
            if !eq_wrap_iter_wrap_iter::<i8>(temp, __first) {
                __first = Self::__parse_ere_dupl_symbol_str___wrap_iter(
                    this,
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    (*this).__marked_count.wrapping_add(1),
                );
            }
        } else {
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_assertion_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            match *__first.deref() as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'\\' => {
                    let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
                    if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) {
                        if *temp.deref() as u8 == b'b' {
                            Self::__push_word_boundary(this, false);
                            __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                        } else if *temp.deref() as u8 == b'B' {
                            Self::__push_word_boundary(this, true);
                            __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                        }
                    }
                }
                b'(' => {
                    let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
                    if !eq_wrap_iter_wrap_iter::<i8>(temp, __last) && *temp.deref() as u8 == b'?' {
                        if !eq_wrap_iter_wrap_iter::<i8>(*__wrap_iter::<*const i8>::inc(&raw mut temp), __last) {
                            match *temp.deref() as u8 {
                                b'=' => {
                                    rt::object!(exp = Self::construct());
                                    (*exp).__flags = (*this).__flags;
                                    temp = Self::__parse::<__wrap_iter<*const i8>>(
                                        exp,
                                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                                        __last,
                                    );
                                    let mexp = (*exp).__marked_count;
                                    Self::__push_lookahead(this, exp, false, (*this).__marked_count);
                                    (*this).__marked_count = (*this).__marked_count.wrapping_add(mexp);
                                    if eq_wrap_iter_wrap_iter::<i8>(temp, __last) || *temp.deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
                                }
                                b'!' => {
                                    rt::object!(exp = Self::construct());
                                    (*exp).__flags = (*this).__flags;
                                    temp = Self::__parse::<__wrap_iter<*const i8>>(
                                        exp,
                                        *__wrap_iter::<*const i8>::inc(&raw mut temp),
                                        __last,
                                    );
                                    let mexp = (*exp).__marked_count;
                                    Self::__push_lookahead(this, exp, true, (*this).__marked_count);
                                    (*this).__marked_count = (*this).__marked_count.wrapping_add(mexp);
                                    if eq_wrap_iter_wrap_iter::<i8>(temp, __last) || *temp.deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *__wrap_iter::<*const i8>::inc(&raw mut temp);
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

    pub unsafe fn __parse_atom_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            match *__first.deref() as u8 {
                b'.' => {
                    Self::__push_match_any_but_newline(this);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'\\' => {
                    __first = Self::__parse_atom_escape_str___wrap_iter(this, __first, __last);
                }
                b'[' => {
                    __first = Self::__parse_bracket_expression_str___wrap_iter(this, __first, __last);
                }
                b'(' => {
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    let mut temp = next::<__wrap_iter<*const i8>>(__first, 1);
                    if !eq_wrap_iter_wrap_iter::<i8>(temp, __last)
                        && *__first.deref() as u8 == b'?'
                        && *temp.deref() as u8 == b':'
                    {
                        (*this).__open_count = (*this).__open_count.wrapping_add(1);
                        __first = Self::__parse_ecma_exp_str___wrap_iter(
                            this,
                            *__wrap_iter::<*const i8>::inc(&raw mut temp),
                            __last,
                        );
                        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) || *__first.deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    } else {
                        Self::__push_begin_marked_subexpression(this);
                        let temp_count = (*this).__marked_count;
                        (*this).__open_count = (*this).__open_count.wrapping_add(1);
                        __first = Self::__parse_ecma_exp_str___wrap_iter(this, __first, __last);
                        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) || *__first.deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        Self::__push_end_marked_subexpression(this, temp_count);
                        (*this).__open_count = (*this).__open_count.wrapping_sub(1);
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = Self::__parse_pattern_character_str___wrap_iter(this, __first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) && *__first.deref() == 92 {
            let t1 = next::<__wrap_iter<*const i8>>(__first, 1);
            if eq_wrap_iter_wrap_iter::<i8>(t1, __last) {
                __throw_regex_error();
            }
            let mut t2 = Self::__parse_decimal_escape_str___wrap_iter(this, t1, __last);
            if !eq_wrap_iter_wrap_iter::<i8>(t2, t1) {
                __first = t2;
            } else {
                t2 = Self::__parse_character_class_escape_str___wrap_iter(this, t1, __last);
                if !eq_wrap_iter_wrap_iter::<i8>(t2, t1) {
                    __first = t2;
                } else {
                    t2 = Self::__parse_character_escape_str___wrap_iter(
                        this,
                        t1,
                        __last,
                        std::ptr::null_mut::<basic_string<i8>>(),
                    );
                    if !eq_wrap_iter_wrap_iter::<i8>(t2, t1) {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            if *__first.deref() as u8 == b'0' {
                Self::__push_char(this, 0);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            } else if b'1' as i8 <= *__first.deref() && *__first.deref() <= b'9' as i8 {
                let mut v = (*__first.deref() as u32).wrapping_sub(b'0' as u32);
                __wrap_iter::<*const i8>::inc(&raw mut __first);
                while !eq_wrap_iter_wrap_iter::<i8>(__first, __last)
                    && b'0' as i8 <= *__first.deref()
                    && *__first.deref() <= b'9' as i8
                {
                    if v >= u32::MAX / 10 {
                        __throw_regex_error();
                    }
                    v = 10u32.wrapping_mul(v).wrapping_add(*__first.deref() as u32).wrapping_sub(b'0' as u32);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                if v == 0 || v > Self::mark_count(this) {
                    __throw_regex_error();
                }
                Self::__push_back_ref(this, v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut ml = std::ptr::null_mut::<__bracket_expression>();
            match *__first.deref() as u8 {
                b'd' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::DIGIT);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'D' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::DIGIT);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b's' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::SPACE);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'S' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::SPACE);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'w' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression::__add_class(ml, ctype_base::ALNUM);
                    __bracket_expression::__add_char(ml, b'_' as i8);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'W' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression::__add_class(ml, ctype_base::ALNUM);
                    __bracket_expression::__add_char(ml, b'_' as i8);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            let mut t = __wrap_iter::<*const i8>::new();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on = *__first.deref() as u8;
            match on {
                b'f' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xC);
                    } else {
                        Self::__push_char(this, 0xC);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'n' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xA);
                    } else {
                        Self::__push_char(this, 0xA);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'r' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xD);
                    } else {
                        Self::__push_char(this, 0xD);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b't' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 9);
                    } else {
                        Self::__push_char(this, 9);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'v' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0xB);
                    } else {
                        Self::__push_char(this, 0xB);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'c' => {
                    t = next::<__wrap_iter<*const i8>>(__first, 1);
                    if !eq_wrap_iter_wrap_iter::<i8>(*&raw mut t, __last) {
                        if (b'A' as i8 <= *t.deref() && *t.deref() <= b'Z' as i8)
                            || (b'a' as i8 <= *t.deref() && *t.deref() <= b'z' as i8)
                        {
                            if !__str.is_null() {
                                <basic_string<i8>>::assign_c(__str, (*t.deref() as i32 % 32) as i8);
                            } else {
                                Self::__push_char(this, (*t.deref() as i32 % 32) as i8);
                            }
                            __first = *__wrap_iter::<*const i8>::inc(&raw mut t);
                        } else {
                            __throw_regex_error();
                        }
                    } else {
                        __throw_regex_error();
                    }
                }
                b'u' | b'x' => {
                    if on == b'u' {
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                        if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                    if eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = regex_traits::value(&raw const (*this).__traits, *__first.deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, sum as i8);
                    } else {
                        Self::__push_char(this, sum as i8);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                b'0' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::assign_c(__str, 0);
                    } else {
                        Self::__push_char(this, 0);
                    }
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
                _ => {
                    if !regex_traits::isctype(&raw const (*this).__traits, *__first.deref(), ctype_base::ALNUM) {
                        if !__str.is_null() {
                            <basic_string<i8>>::assign_c(__str, *__first.deref());
                        } else {
                            Self::__push_char(this, *__first.deref());
                        }
                        __wrap_iter::<*const i8>::inc(&raw mut __first);
                    } else {
                        __throw_regex_error();
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_pattern_character_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            match *__first.deref() as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    Self::__push_char(this, *__first.deref());
                    __wrap_iter::<*const i8>::inc(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end;
        let mut t1 = find_str___wrap_iter(__first, __last, b'\n' as i8);
        if !eq_wrap_iter_wrap_iter::<i8>(t1, __first) {
            Self::__parse_basic_reg_exp_str___wrap_iter(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            t1 = find_str___wrap_iter(__first, __last, b'\n' as i8);
            let sb = (*this).__end;
            if !eq_wrap_iter_wrap_iter::<i8>(t1, __first) {
                Self::__parse_basic_reg_exp_str___wrap_iter(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep_str___wrap_iter(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end;
        let mut t1 = find_str___wrap_iter(__first, __last, b'\n' as i8);
        if !eq_wrap_iter_wrap_iter::<i8>(t1, __first) {
            Self::__parse_extended_reg_exp_str___wrap_iter(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            __wrap_iter::<*const i8>::inc(&raw mut __first);
        }
        while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
            t1 = find_str___wrap_iter(__first, __last, b'\n' as i8);
            let sb = (*this).__end;
            if !eq_wrap_iter_wrap_iter::<i8>(t1, __first) {
                Self::__parse_extended_reg_exp_str___wrap_iter(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
                __wrap_iter::<*const i8>::inc(&raw mut __first);
            }
        }
        __first
    }
}

#[inline]
pub unsafe fn regex_search_str(
    __first: *const i8,
    __last: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    basic_regex::__search(__e, __first, __last, __m, __flags)
}

#[inline]
pub unsafe fn regex_search_cmatch(
    __str: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    basic_regex::__search(__e, __str, __str.add(regex_traits::length(__str)), __m, __flags)
}

#[inline]
pub unsafe fn regex_search(__str: *const i8, __e: *const basic_regex, __flags: match_flag_type) -> bool {
    rt::scoped!(match_results<*const i8>, m = match_results::<*const i8>::new());
    regex_search_cmatch(__str, &raw mut m, __e, __flags)
}

// regex_match

pub unsafe fn regex_match_str_cmatch(
    __first: *const i8,
    __last: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    let mut r = regex_search_str(
        __first,
        __last,
        __m,
        __e,
        bitor_match_flag_type(bitor_match_flag_type(__flags, MATCH_CONTINUOUS), FULL_MATCH),
    );
    if r {
        r = !(*match_results::<*const i8>::suffix(__m)).matched;
        if !r {
            VectorCsubMatch::clear(&raw mut (*__m).__matches);
        }
    }
    r
}

#[inline]
pub unsafe fn regex_match_str(
    __first: *const i8,
    __last: *const i8,
    __e: *const basic_regex,
    __flags: match_flag_type,
) -> bool {
    rt::scoped!(match_results<*const i8>, m = match_results::<*const i8>::new());
    regex_match_str_cmatch(__first, __last, &raw mut m, __e, __flags)
}

#[inline]
pub unsafe fn regex_match(__str: *const i8, __e: *const basic_regex, __flags: match_flag_type) -> bool {
    regex_match_str(__str, __str.add(regex_traits::length(__str)), __e, __flags)
}
