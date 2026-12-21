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

use crate::imports::{__get_classname, __get_collation_name, assign_locale};
use crate::lib::algorithm::{find_wrap_iter, search};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, next};
use crate::lib::locale_dir::ctype_base;
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::regex::{
    ECMA_SCRIPT, FULL_MATCH, MATCH_CONTINUOUS, __bracket_expression, __empty_state, __get_grammar, __owns_one_state,
    __throw_regex_error, bitand, bitor_assign, bitor_match_flag_type, cmatch, match_flag_type, regex, regex_traits,
    syntax_option_type,
};
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl regex_traits {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        assign_locale(self.__loc.p().raw(), other.__loc.p().raw());
        self.m().__ct = other.__ct;
        self.m().__col = other.__col;
        self.p()
    }

    pub unsafe fn __lookup_collatename_str_wrap_iter(
        &self,
        ret: Ptr<string>,
        __f: __wrap_iter<Ptr<i8>>,
        __l: __wrap_iter<Ptr<i8>>,
        p3: i8,
    ) {
        rt::scoped!(string, s = string::with_first(__f, __l, rt::zeroed!(allocator<i8>)));
        *ret.m() = string::new();
        let _r = rt::guard(ret);
        if !s.empty() {
            {
                rt::temp!(t, string);
                ret.assign_move({
                    __get_collation_name(t.p().raw(), s.c_str().raw());
                    t.live()
                });
            }
            if ret.empty() && s.size() <= 2 {
                {
                    rt::object!(string, t = self.__col.transform(s.data_mut(), s.data_mut().add(s.size())));
                    ret.assign_move(t);
                }
                if ret.size() == 1 || ret.size() == 12 {
                    ret.assign_str_str_2(s.p());
                } else {
                    ret.clear();
                }
            }
        }
        core::mem::forget(_r);
    }

    pub unsafe fn __lookup_classname_wrap_iter(
        &self,
        __f: __wrap_iter<Ptr<i8>>,
        __l: __wrap_iter<Ptr<i8>>,
        __icase: bool,
        p4: i8,
    ) -> u16 {
        rt::scoped!(string, s = string::with_first(__f, __l, rt::zeroed!(allocator<i8>)));
        self.__ct.tolower_ptr(s.index_mut(0), s.index_mut(0).add(s.size()));
        __get_classname(s.c_str().raw(), __icase)
    }
}

impl regex {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.__traits.assign_move(other.__traits.p());
        self.m().__flags = other.__flags;
        self.m().__marked_count = other.__marked_count;
        self.m().__loop_count = other.__loop_count;
        self.m().__open_count = other.__open_count;
        self.__start.assign_move(other.__start.p());
        self.m().__end = other.__end;
        self.p()
    }

    ///     basic_regex(const basic_regex&) = default;
    ///     basic_regex(basic_regex&&) = default;
    #[inline]
    pub unsafe fn construct_with_string(&self, __p: Ptr<string>, __f: syntax_option_type) {
        self.__traits.construct();
        self.m().__flags = __f;
        self.m().__marked_count = 0;
        self.m().__loop_count = 0;
        self.m().__open_count = 0;
        self.m().__start = <shared_ptr<__empty_state>>::new();
        self.m().__end = Ptr::null();
        self.__init_wrap_iter(__p.begin(), __p.end());
    }

    pub unsafe fn __init_wrap_iter(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) {
        if __get_grammar(self.__flags) == 0 {
            bitor_assign(self.__flags.p(), ECMA_SCRIPT);
        }
        let temp = self.__parse(__first, __last);
        if !eq_wrap_iter(temp, __last) {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse_basic_reg_exp_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            if *__first.deref() as u8 == b'^' {
                self.__push_l_anchor();
                __first.inc();
            }
            if !eq_wrap_iter(__first, __last) {
                __first = self.__parse_re_expression_wrap_iter(__first, __last);
                if !eq_wrap_iter(__first, __last) {
                    let temp = next(__first, 1);
                    if eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'$' {
                        self.__push_r_anchor();
                        __first.inc();
                    }
                }
            }
            if !eq_wrap_iter(__first, __last) {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_extended_reg_exp_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let sa = self.__end;
        let mut temp = self.__parse_ere_branch_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            __throw_regex_error();
        }
        __first = temp;
        while !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'|' {
            let sb = self.__end;
            temp = self.__parse_ere_branch_wrap_iter(*__first.inc(), __last);
            if eq_wrap_iter(temp, __first) {
                __throw_regex_error();
            }
            self.__push_alternation(sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ere_branch_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut temp = self.__parse_ere_expression_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = self.__parse_ere_expression_wrap_iter(__first, __last);
            if eq_wrap_iter(temp, __first) {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ere_expression_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let e = self.__end;
        let mexp_begin = self.__marked_count;
        let mut temp = self.__parse_one_char_or_coll_elem_ere_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) && !eq_wrap_iter(temp, __last) {
            match *temp.deref() as u8 {
                b'^' => {
                    self.__push_l_anchor();
                    temp.inc();
                }
                b'$' => {
                    self.__push_r_anchor();
                    temp.inc();
                }
                b'(' => {
                    self.__push_begin_marked_subexpression();
                    let temp_count = self.__marked_count;
                    self.m().__open_count = self.__open_count.wrapping_add(1);
                    temp = self.__parse_extended_reg_exp_wrap_iter(*temp.inc(), __last);
                    if eq_wrap_iter(temp, __last) || *temp.deref() as u8 != b')' {
                        __throw_regex_error();
                    }
                    self.__push_end_marked_subexpression(temp_count);
                    self.m().__open_count = self.__open_count.wrapping_sub(1);
                    temp.inc();
                }
                _ => {}
            }
        }
        if !eq_wrap_iter(temp, __first) {
            temp = self.__parse_ere_dupl_symbol_wrap_iter(
                temp,
                __last,
                e,
                mexp_begin.wrapping_add(1),
                self.__marked_count.wrapping_add(1),
            );
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_re_expression_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        loop {
            let temp = self.__parse_simple_re_wrap_iter(__first, __last);
            if eq_wrap_iter(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_re_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let e = self.__end;
            let mexp_begin = self.__marked_count;
            let temp = self.__parse_nondupl_re_wrap_iter(__first, __last);
            if !eq_wrap_iter(temp, __first) {
                __first = self.__parse_re_dupl_symbol_wrap_iter(
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    self.__marked_count.wrapping_add(1),
                );
            }
        }
        __first
    }

    pub unsafe fn __parse_nondupl_re_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut temp = __first;
        __first = self.__parse_one_char_or_coll_elem_re_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            temp = self.__parse_back_open_paren_wrap_iter(__first, __last);
            if !eq_wrap_iter(temp, __first) {
                self.__push_begin_marked_subexpression();
                let temp_count = self.__marked_count;
                __first = self.__parse_re_expression_wrap_iter(temp, __last);
                temp = self.__parse_back_close_paren_wrap_iter(__first, __last);
                if eq_wrap_iter(temp, __first) {
                    __throw_regex_error();
                }
                self.__push_end_marked_subexpression(temp_count);
                __first = temp;
            } else {
                __first = self.__parse_backref_wrap_iter(__first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_re_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut temp = self.__parse_ord_char_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            temp = self.__parse_quoted_char_wrap_iter(__first, __last);
            if eq_wrap_iter(temp, __first) {
                if !eq_wrap_iter(temp, __last) && *temp.deref() as u8 == b'.' {
                    self.__push_match_any();
                    temp.inc();
                } else {
                    temp = self.__parse_bracket_expression_wrap_iter(__first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ere_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut temp = self.__parse_ord_char_ere_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            temp = self.__parse_quoted_char_ere_wrap_iter(__first, __last);
            if eq_wrap_iter(temp, __first) {
                if !eq_wrap_iter(temp, __last) && *temp.deref() as u8 == b'.' {
                    self.__push_match_any();
                    temp.inc();
                } else {
                    temp = self.__parse_bracket_expression_wrap_iter(__first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_back_open_paren_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'(' {
                    __first = *temp.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_paren_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b')' {
                    __first = *temp.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_open_brace_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'{' {
                    __first = *temp.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_back_close_brace_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 && *temp.deref() as u8 == b'}' {
                    __first = *temp.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_backref_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) && *__first.deref() == 92 && self.__test_back_ref(*temp.deref()) {
                __first = *temp.inc();
            }
        }
        __first
    }

    pub unsafe fn __parse_ord_char_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first.deref() as u8 == b'.' || *__first.deref() == 92 || *__first.deref() as u8 == b'[' {
                return __first;
            }
            self.__push_char(*__first.deref());
            __first.inc();
        }
        __first
    }

    pub unsafe fn __parse_ord_char_ere_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            match *__first.deref() as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if self.__open_count == 0 {
                        self.__push_char(*__first.deref());
                        __first.inc();
                    }
                }
                _ => {
                    self.__push_char(*__first.deref());
                    __first.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 {
                    match *temp.deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            self.__push_char(*temp.deref());
                            __first = *temp.inc();
                        }
                        _ => {}
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_quoted_char_ere_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let temp = next(__first, 1);
            if !eq_wrap_iter(temp, __last) {
                if *__first.deref() == 92 {
                    match *temp.deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            self.__push_char(*temp.deref());
                            __first = *temp.inc();
                        }
                        _ => {
                            if __get_grammar(self.__flags) == 64 {
                                __first = self.__parse_awk_escape_wrap_iter(*__first.inc(), __last, Ptr::null());
                            } else if self.__test_back_ref(*temp.deref()) {
                                __first = *temp.inc();
                            }
                        }
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_re_dupl_symbol_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            if *__first.deref() as u8 == b'*' {
                self.__push_greedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                __first.inc();
            } else {
                let mut temp = self.__parse_back_open_brace_wrap_iter(__first, __last);
                if !eq_wrap_iter(temp, __first) {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = self.__parse_dup_count_wrap_iter(__first, __last, min.p());
                    if eq_wrap_iter(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if eq_wrap_iter(__first, __last) {
                        __throw_regex_error();
                    }
                    if *__first.deref() as u8 != b',' {
                        temp = self.__parse_back_close_brace_wrap_iter(__first, __last);
                        if eq_wrap_iter(temp, __first) {
                            __throw_regex_error();
                        }
                        self.__push_loop(
                            min as usize,
                            min as usize,
                            __s,
                            __mexp_begin as usize,
                            __mexp_end as usize,
                            true,
                        );
                        __first = temp;
                    } else {
                        __first.inc(); // consume ','
                        let mut max: i32 = -1;
                        __first = self.__parse_dup_count_wrap_iter(__first, __last, max.p());
                        temp = self.__parse_back_close_brace_wrap_iter(__first, __last);
                        if eq_wrap_iter(temp, __first) {
                            __throw_regex_error();
                        }
                        if max == -1 {
                            self.__push_greedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                        } else {
                            if max < min {
                                __throw_regex_error();
                            }
                            self.__push_loop(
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

    pub unsafe fn __parse_ere_dupl_symbol_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __s: Ptr<__owns_one_state>,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let grammar = __get_grammar(self.__flags);
            match *__first.deref() as u8 {
                b'*' => {
                    __first.inc();
                    if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                        __first.inc();
                        self.__push_nongreedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                    } else {
                        self.__push_greedy_inf_repeat(0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __first.inc();
                    if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                        __first.inc();
                        self.__push_nongreedy_inf_repeat(1, __s, __mexp_begin, __mexp_end);
                    } else {
                        self.__push_greedy_inf_repeat(1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __first.inc();
                    if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                        __first.inc();
                        self.__push_loop(0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        self.__push_loop(0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    let mut temp = self.__parse_dup_count_wrap_iter(*__first.inc(), __last, min.p());
                    if eq_wrap_iter(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if eq_wrap_iter(__first, __last) {
                        __throw_regex_error();
                    }
                    match *__first.deref() as u8 {
                        b'}' => {
                            __first.inc();
                            if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                                __first.inc();
                                self.__push_loop(
                                    min as usize,
                                    min as usize,
                                    __s,
                                    __mexp_begin as usize,
                                    __mexp_end as usize,
                                    false,
                                );
                            } else {
                                self.__push_loop(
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
                            __first.inc();
                            if eq_wrap_iter(__first, __last) {
                                __throw_regex_error();
                            }
                            if *__first.deref() as u8 == b'}' {
                                __first.inc();
                                if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                                    __first.inc();
                                    self.__push_nongreedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                                } else {
                                    self.__push_greedy_inf_repeat(min as usize, __s, __mexp_begin, __mexp_end);
                                }
                            } else {
                                let mut max: i32 = -1;
                                temp = self.__parse_dup_count_wrap_iter(__first, __last, max.p());
                                if eq_wrap_iter(temp, __first) {
                                    __throw_regex_error();
                                }
                                __first = temp;
                                if eq_wrap_iter(__first, __last) || *__first.deref() as u8 != b'}' {
                                    __throw_regex_error();
                                }
                                __first.inc();
                                if max < min {
                                    __throw_regex_error();
                                }
                                if grammar == 512 && !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'?' {
                                    __first.inc();
                                    self.__push_loop(
                                        min as usize,
                                        max as usize,
                                        __s,
                                        __mexp_begin as usize,
                                        __mexp_end as usize,
                                        false,
                                    );
                                } else {
                                    self.__push_loop(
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

    pub unsafe fn __parse_bracket_expression_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'[' {
            __first.inc();
            if eq_wrap_iter(__first, __last) {
                __throw_regex_error();
            }
            let mut negate = false;
            if *__first.deref() as u8 == b'^' {
                __first.inc();
                negate = true;
            }
            let ml = self.__start_matching_list(negate);
            // __ml owned by *this
            if eq_wrap_iter(__first, __last) {
                __throw_regex_error();
            }
            if __get_grammar(self.__flags) != 512 && *__first.deref() as u8 == b']' {
                ml.__add_char(b']' as i8);
                __first.inc();
            }
            __first = self.__parse_follow_list_wrap_iter(__first, __last, ml);
            if eq_wrap_iter(__first, __last) {
                __throw_regex_error();
            }
            if *__first.deref() as u8 == b'-' {
                ml.__add_char(b'-' as i8);
                __first.inc();
            }
            if eq_wrap_iter(__first, __last) || *__first.deref() as u8 != b']' {
                __throw_regex_error();
            }
            __first.inc();
        }
        __first
    }

    pub unsafe fn __parse_follow_list_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __ml: Ptr<__bracket_expression>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            loop {
                let temp = self.__parse_expression_term_wrap_iter(__first, __last, __ml);
                if eq_wrap_iter(temp, __first) {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __ml: Ptr<__bracket_expression>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) && *__first.deref() as u8 != b']' {
            let mut temp = next(__first, 1);
            rt::scoped!(string, start_range = string::new());
            if !eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'[' {
                if *temp.deref() as u8 == b'=' {
                    return self.__parse_equivalence_class_wrap_iter(*temp.inc(), __last, __ml);
                } else if *temp.deref() as u8 == b':' {
                    return self.__parse_character_class_wrap_iter(*temp.inc(), __last, __ml);
                } else if *temp.deref() as u8 == b'.' {
                    __first = self.__parse_collating_symbol_wrap_iter(*temp.inc(), __last, start_range.p());
                }
            }
            let grammar = __get_grammar(self.__flags);
            if start_range.empty() {
                if (grammar == 512 || grammar == 64) && *__first.deref() == 92 {
                    if grammar == 512 {
                        __first = self.__parse_class_escape_wrap_iter(*__first.inc(), __last, start_range.p(), __ml);
                    } else {
                        __first = self.__parse_awk_escape_wrap_iter(*__first.inc(), __last, start_range.p());
                    }
                } else {
                    start_range.assign_value_2(*__first.deref());
                    __first.inc();
                }
            }
            if !eq_wrap_iter(__first, __last) && *__first.deref() as u8 != b']' {
                temp = next(__first, 1);
                if !eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'-' && *temp.deref() as u8 != b']' {
                    // parse a range
                    rt::scoped!(string, end_range = string::new());
                    __first = temp;
                    temp.inc();
                    if !eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'[' && *temp.deref() as u8 == b'.' {
                        __first = self.__parse_collating_symbol_wrap_iter(*temp.inc(), __last, end_range.p());
                    } else if (grammar == 512 || grammar == 64) && *__first.deref() == 92 {
                        if grammar == 512 {
                            __first = self.__parse_class_escape_wrap_iter(*__first.inc(), __last, end_range.p(), __ml);
                        } else {
                            __first = self.__parse_awk_escape_wrap_iter(*__first.inc(), __last, end_range.p());
                        }
                    } else {
                        end_range.assign_value_2(*__first.deref());
                        __first.inc();
                    }
                    __ml.__add_range(
                        Ptr::to(&mut rt::scoped(string::new_move(start_range.p())).0),
                        Ptr::to(&mut rt::scoped(string::new_move(end_range.p())).0),
                    );
                } else if !start_range.empty() {
                    if start_range.size() == 1 {
                        __ml.__add_char(*start_range.index_mut(0));
                    } else {
                        __ml.__add_digraph(*start_range.index_mut(0), *start_range.index_mut(1));
                    }
                }
            } else if !start_range.empty() {
                if start_range.size() == 1 {
                    __ml.__add_char(*start_range.index_mut(0));
                } else {
                    __ml.__add_digraph(*start_range.index_mut(0), *start_range.index_mut(1));
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_class_escape_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __str: Ptr<string>,
        __ml: Ptr<__bracket_expression>,
    ) -> __wrap_iter<Ptr<i8>> {
        if eq_wrap_iter(__first, __last) {
            __throw_regex_error();
        }
        match *__first.deref() as u8 {
            0 => {
                __str.assign_value_2(*__first.deref());
                return *__first.inc();
            }
            b'b' => {
                __str.assign_value_2(8);
                return *__first.inc();
            }
            b'd' => {
                __ml.__add_class(ctype_base::DIGIT);
                return *__first.inc();
            }
            b'D' => {
                __ml.__add_neg_class(ctype_base::DIGIT);
                return *__first.inc();
            }
            b's' => {
                __ml.__add_class(ctype_base::SPACE);
                return *__first.inc();
            }
            b'S' => {
                __ml.__add_neg_class(ctype_base::SPACE);
                return *__first.inc();
            }
            b'w' => {
                __ml.__add_class(ctype_base::ALNUM);
                __ml.__add_char(b'_' as i8);
                return *__first.inc();
            }
            b'W' => {
                __ml.__add_neg_class(ctype_base::ALNUM);
                __ml.__add_neg_char(b'_' as i8);
                return *__first.inc();
            }
            _ => {}
        }
        __first = self.__parse_character_escape_wrap_iter(__first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __str: Ptr<string>,
    ) -> __wrap_iter<Ptr<i8>> {
        if eq_wrap_iter(__first, __last) {
            __throw_regex_error();
        }
        match *__first.deref() as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    __str.assign_value_2(*__first.deref());
                } else {
                    self.__push_char(*__first.deref());
                }
                return *__first.inc();
            }
            b'a' => {
                if !__str.is_null() {
                    __str.assign_value_2(7);
                } else {
                    self.__push_char(7);
                }
                return *__first.inc();
            }
            b'b' => {
                if !__str.is_null() {
                    __str.assign_value_2(8);
                } else {
                    self.__push_char(8);
                }
                return *__first.inc();
            }
            b'f' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xC);
                } else {
                    self.__push_char(0xC);
                }
                return *__first.inc();
            }
            b'n' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xA);
                } else {
                    self.__push_char(0xA);
                }
                return *__first.inc();
            }
            b'r' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xD);
                } else {
                    self.__push_char(0xD);
                }
                return *__first.inc();
            }
            b't' => {
                if !__str.is_null() {
                    __str.assign_value_2(9);
                } else {
                    self.__push_char(9);
                }
                return *__first.inc();
            }
            b'v' => {
                if !__str.is_null() {
                    __str.assign_value_2(0xB);
                } else {
                    self.__push_char(0xB);
                }
                return *__first.inc();
            }
            _ => {}
        }
        if b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8 {
            let mut val = (*__first.deref() as u32).wrapping_sub(b'0' as u32);
            if !eq_wrap_iter(*__first.inc(), __last)
                && (b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8)
            {
                val = 8u32.wrapping_mul(val).wrapping_add(*__first.deref() as u32).wrapping_sub(b'0' as u32);
                if !eq_wrap_iter(*__first.inc(), __last)
                    && (b'0' as i8 <= *__first.deref() && *__first.deref() <= b'7' as i8)
                {
                    val = 8u32
                        .wrapping_mul(val)
                        .wrapping_add(*__first.post_inc(0).deref() as u32)
                        .wrapping_sub(b'0' as u32);
                }
            }
            if !__str.is_null() {
                __str.assign_value_2(val as i8);
            } else {
                self.__push_char(val as i8);
            }
        } else {
            __throw_regex_error();
        }
        __first
    }

    pub unsafe fn __parse_equivalence_class_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __ml: Ptr<__bracket_expression>,
    ) -> __wrap_iter<Ptr<i8>> {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, equal_close.p().cast(), equal_close.p().cast::<i8>().add(2));
        if eq_wrap_iter(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        rt::object!(string, mut collate_name = self.__traits.lookup_collatename::<__wrap_iter<Ptr<i8>>>(__first, temp));
        if collate_name.empty() {
            __throw_regex_error();
        }
        rt::object!(string, mut equiv_name = self.__traits.transform_primary::<__wrap_iter<Ptr<i8>>>(collate_name.begin_mut(), collate_name.end_mut()));
        if !equiv_name.empty() {
            __ml.__add_equivalence(equiv_name.p());
        } else {
            match collate_name.size() {
                1 => {
                    __ml.__add_char(*collate_name.index_mut(0));
                }
                2 => {
                    __ml.__add_digraph(*collate_name.index_mut(0), *collate_name.index_mut(1));
                }
                _ => {
                    __throw_regex_error();
                }
            }
        }
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __ml: Ptr<__bracket_expression>,
    ) -> __wrap_iter<Ptr<i8>> {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, colon_close.p().cast(), colon_close.p().cast::<i8>().add(2));
        if eq_wrap_iter(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = self.__traits.lookup_classname(__first, temp, bitand(self.__flags, 1) != 0);
        if class_type == 0 {
            __throw_regex_error();
        }
        __ml.__add_class(class_type);
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __col_sym: Ptr<string>,
    ) -> __wrap_iter<Ptr<i8>> {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search::<_, Ptr<i8>>(__first, __last, dot_close.p().cast(), dot_close.p().cast::<i8>().add(2));
        if eq_wrap_iter(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::object!(string, t = self.__traits.lookup_collatename::<__wrap_iter<Ptr<i8>>>(__first, temp));
            __col_sym.assign_move(t);
        }
        match __col_sym.size() {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = next(temp, 2);
        __first
    }

    pub unsafe fn __parse_dup_count_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __c: Ptr<i32>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let mut val = self.__traits.value(*__first.deref(), 10);
            if val != -1 {
                *__c.m() = val;
                __first.inc();
                while !eq_wrap_iter(__first, __last) && {
                    val = self.__traits.value(*__first.deref(), 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c.m() = (*__c).wrapping_mul(10);
                    *__c.m() = (*__c).wrapping_add(val);
                    __first.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let sa = self.__end;
        let mut temp = self.__parse_alternative_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            self.__push_empty();
        }
        __first = temp;
        while !eq_wrap_iter(__first, __last) && *__first.deref() as u8 == b'|' {
            let sb = self.__end;
            temp = self.__parse_alternative_wrap_iter(*__first.inc(), __last);
            if eq_wrap_iter(temp, __first) {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        loop {
            let temp = self.__parse_term_wrap_iter(__first, __last);
            if eq_wrap_iter(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let mut temp = self.__parse_assertion_wrap_iter(__first, __last);
        if eq_wrap_iter(temp, __first) {
            let e = self.__end;
            let mexp_begin = self.__marked_count;
            temp = self.__parse_atom_wrap_iter(__first, __last);
            if !eq_wrap_iter(temp, __first) {
                __first = self.__parse_ere_dupl_symbol_wrap_iter(
                    temp,
                    __last,
                    e,
                    mexp_begin.wrapping_add(1),
                    self.__marked_count.wrapping_add(1),
                );
            }
        } else {
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_assertion_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            match *__first.deref() as u8 {
                b'^' => {
                    self.__push_l_anchor();
                    __first.inc();
                }
                b'$' => {
                    self.__push_r_anchor();
                    __first.inc();
                }
                b'\\' => {
                    let mut temp = next(__first, 1);
                    if !eq_wrap_iter(temp, __last) {
                        if *temp.deref() as u8 == b'b' {
                            self.__push_word_boundary(false);
                            __first = *temp.inc();
                        } else if *temp.deref() as u8 == b'B' {
                            self.__push_word_boundary(true);
                            __first = *temp.inc();
                        }
                    }
                }
                b'(' => {
                    let mut temp = next(__first, 1);
                    if !eq_wrap_iter(temp, __last) && *temp.deref() as u8 == b'?' {
                        if !eq_wrap_iter(*temp.inc(), __last) {
                            match *temp.deref() as u8 {
                                b'=' => {
                                    rt::object!(exp = Self::construct());
                                    exp.m().__flags = self.__flags;
                                    temp = exp.__parse(*temp.inc(), __last);
                                    let mexp = exp.__marked_count;
                                    self.__push_lookahead(exp, false, self.__marked_count);
                                    self.m().__marked_count = self.__marked_count.wrapping_add(mexp);
                                    if eq_wrap_iter(temp, __last) || *temp.deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *temp.inc();
                                }
                                b'!' => {
                                    rt::object!(exp = Self::construct());
                                    exp.m().__flags = self.__flags;
                                    temp = exp.__parse(*temp.inc(), __last);
                                    let mexp = exp.__marked_count;
                                    self.__push_lookahead(exp, true, self.__marked_count);
                                    self.m().__marked_count = self.__marked_count.wrapping_add(mexp);
                                    if eq_wrap_iter(temp, __last) || *temp.deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *temp.inc();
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

    pub unsafe fn __parse_atom_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            match *__first.deref() as u8 {
                b'.' => {
                    self.__push_match_any_but_newline();
                    __first.inc();
                }
                b'\\' => {
                    __first = self.__parse_atom_escape_wrap_iter(__first, __last);
                }
                b'[' => {
                    __first = self.__parse_bracket_expression_wrap_iter(__first, __last);
                }
                b'(' => {
                    __first.inc();
                    if eq_wrap_iter(__first, __last) {
                        __throw_regex_error();
                    }
                    let temp = next(__first, 1);
                    if !eq_wrap_iter(temp, __last) && *__first.deref() as u8 == b'?' && *temp.deref() as u8 == b':' {
                        self.m().__open_count = self.__open_count.wrapping_add(1);
                        __first = self.__parse_ecma_exp_wrap_iter(*temp.inc(), __last);
                        if eq_wrap_iter(__first, __last) || *__first.deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        self.m().__open_count = self.__open_count.wrapping_sub(1);
                        __first.inc();
                    } else {
                        self.__push_begin_marked_subexpression();
                        let temp_count = self.__marked_count;
                        self.m().__open_count = self.__open_count.wrapping_add(1);
                        __first = self.__parse_ecma_exp_wrap_iter(__first, __last);
                        if eq_wrap_iter(__first, __last) || *__first.deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        self.__push_end_marked_subexpression(temp_count);
                        self.m().__open_count = self.__open_count.wrapping_sub(1);
                        __first.inc();
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = self.__parse_pattern_character_wrap_iter(__first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) && *__first.deref() == 92 {
            let t1 = next(__first, 1);
            if eq_wrap_iter(t1, __last) {
                __throw_regex_error();
            }
            let mut t2 = self.__parse_decimal_escape_wrap_iter(t1, __last);
            if !eq_wrap_iter(t2, t1) {
                __first = t2;
            } else {
                t2 = self.__parse_character_class_escape_wrap_iter(t1, __last);
                if !eq_wrap_iter(t2, t1) {
                    __first = t2;
                } else {
                    t2 = self.__parse_character_escape_wrap_iter(t1, __last, Ptr::null());
                    if !eq_wrap_iter(t2, t1) {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            if *__first.deref() as u8 == b'0' {
                self.__push_char(0);
                __first.inc();
            } else if b'1' as i8 <= *__first.deref() && *__first.deref() <= b'9' as i8 {
                let mut v = (*__first.deref() as u32).wrapping_sub(b'0' as u32);
                __first.inc();
                while !eq_wrap_iter(__first, __last) && b'0' as i8 <= *__first.deref() && *__first.deref() <= b'9' as i8
                {
                    if v >= u32::MAX / 10 {
                        __throw_regex_error();
                    }
                    v = 10u32.wrapping_mul(v).wrapping_add(*__first.deref() as u32).wrapping_sub(b'0' as u32);
                    __first.inc();
                }
                if v == 0 || v > self.mark_count() {
                    __throw_regex_error();
                }
                self.__push_back_ref(v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let mut ml = Ptr::<__bracket_expression>::null();
            match *__first.deref() as u8 {
                b'd' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::DIGIT);
                    __first.inc();
                }
                b'D' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::DIGIT);
                    __first.inc();
                }
                b's' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::SPACE);
                    __first.inc();
                }
                b'S' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::SPACE);
                    __first.inc();
                }
                b'w' => {
                    ml = self.__start_matching_list(false);
                    ml.__add_class(ctype_base::ALNUM);
                    ml.__add_char(b'_' as i8);
                    __first.inc();
                }
                b'W' => {
                    ml = self.__start_matching_list(true);
                    ml.__add_class(ctype_base::ALNUM);
                    ml.__add_char(b'_' as i8);
                    __first.inc();
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __str: Ptr<string>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            let mut t = __wrap_iter::<Ptr<i8>>::new();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on = *__first.deref() as u8;
            match on {
                b'f' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xC);
                    } else {
                        self.__push_char(0xC);
                    }
                    __first.inc();
                }
                b'n' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xA);
                    } else {
                        self.__push_char(0xA);
                    }
                    __first.inc();
                }
                b'r' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xD);
                    } else {
                        self.__push_char(0xD);
                    }
                    __first.inc();
                }
                b't' => {
                    if !__str.is_null() {
                        __str.assign_value_2(9);
                    } else {
                        self.__push_char(9);
                    }
                    __first.inc();
                }
                b'v' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0xB);
                    } else {
                        self.__push_char(0xB);
                    }
                    __first.inc();
                }
                b'c' => {
                    t = next(__first, 1);
                    if !eq_wrap_iter(t, __last) {
                        if (b'A' as i8 <= *t.deref() && *t.deref() <= b'Z' as i8)
                            || (b'a' as i8 <= *t.deref() && *t.deref() <= b'z' as i8)
                        {
                            if !__str.is_null() {
                                __str.assign_value_2((*t.deref() as i32 % 32) as i8);
                            } else {
                                self.__push_char((*t.deref() as i32 % 32) as i8);
                            }
                            __first = *t.inc();
                        } else {
                            __throw_regex_error();
                        }
                    } else {
                        __throw_regex_error();
                    }
                }
                b'u' | b'x' => {
                    if on == b'u' {
                        __first.inc();
                        if eq_wrap_iter(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = self.__traits.value(*__first.deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __first.inc();
                        if eq_wrap_iter(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = self.__traits.value(*__first.deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __first.inc();
                    if eq_wrap_iter(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = self.__traits.value(*__first.deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __first.inc();
                    if eq_wrap_iter(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = self.__traits.value(*__first.deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        __str.assign_value_2(sum as i8);
                    } else {
                        self.__push_char(sum as i8);
                    }
                    __first.inc();
                }
                b'0' => {
                    if !__str.is_null() {
                        __str.assign_value_2(0);
                    } else {
                        self.__push_char(0);
                    }
                    __first.inc();
                }
                _ => {
                    if !self.__traits.isctype(*__first.deref(), ctype_base::ALNUM) {
                        if !__str.is_null() {
                            __str.assign_value_2(*__first.deref());
                        } else {
                            self.__push_char(*__first.deref());
                        }
                        __first.inc();
                    } else {
                        __throw_regex_error();
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_pattern_character_wrap_iter(
        &self,
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        if !eq_wrap_iter(__first, __last) {
            match *__first.deref() as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    self.__push_char(*__first.deref());
                    __first.inc();
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let sa = self.__end;
        let mut t1 = find_wrap_iter(__first, __last, b'\n' as i8);
        if !eq_wrap_iter(t1, __first) {
            self.__parse_basic_reg_exp_wrap_iter(__first, t1);
        } else {
            self.__push_empty();
        }
        __first = t1;
        if !eq_wrap_iter(__first, __last) {
            __first.inc();
        }
        while !eq_wrap_iter(__first, __last) {
            t1 = find_wrap_iter(__first, __last, b'\n' as i8);
            let sb = self.__end;
            if !eq_wrap_iter(t1, __first) {
                self.__parse_basic_reg_exp_wrap_iter(__first, t1);
            } else {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = t1;
            if !eq_wrap_iter(__first, __last) {
                __first.inc();
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep_wrap_iter(
        &self,
        mut __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
    ) -> __wrap_iter<Ptr<i8>> {
        let sa = self.__end;
        let mut t1 = find_wrap_iter(__first, __last, b'\n' as i8);
        if !eq_wrap_iter(t1, __first) {
            self.__parse_extended_reg_exp_wrap_iter(__first, t1);
        } else {
            self.__push_empty();
        }
        __first = t1;
        if !eq_wrap_iter(__first, __last) {
            __first.inc();
        }
        while !eq_wrap_iter(__first, __last) {
            t1 = find_wrap_iter(__first, __last, b'\n' as i8);
            let sb = self.__end;
            if !eq_wrap_iter(t1, __first) {
                self.__parse_extended_reg_exp_wrap_iter(__first, t1);
            } else {
                self.__push_empty();
            }
            self.__push_alternation(sa, sb);
            __first = t1;
            if !eq_wrap_iter(__first, __last) {
                __first.inc();
            }
        }
        __first
    }
}

#[inline]
pub unsafe fn regex_search_str(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __m: Ptr<cmatch>,
    __e: Ptr<regex>,
    __flags: match_flag_type,
) -> bool {
    __e.__search(__first, __last, __m, __flags)
}

#[inline]
pub unsafe fn regex_search_cmatch(__str: Ptr<i8>, __m: Ptr<cmatch>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    __e.__search(__str, __str.add(regex_traits::length(__str)), __m, __flags)
}

#[inline]
pub unsafe fn regex_search(__str: Ptr<i8>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, m = cmatch::new());
    regex_search_cmatch(__str, m.p(), __e, __flags)
}

// regex_match

pub unsafe fn regex_match_str_cmatch(
    __first: Ptr<i8>,
    __last: Ptr<i8>,
    __m: Ptr<cmatch>,
    __e: Ptr<regex>,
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
        r = !__m.suffix().matched;
        if !r {
            __m.__matches.clear();
        }
    }
    r
}

#[inline]
pub unsafe fn regex_match_str(__first: Ptr<i8>, __last: Ptr<i8>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    rt::scoped!(cmatch, m = cmatch::new());
    regex_match_str_cmatch(__first, __last, m.p(), __e, __flags)
}

#[inline]
pub unsafe fn regex_match(__str: Ptr<i8>, __e: Ptr<regex>, __flags: match_flag_type) -> bool {
    regex_match_str(__str, __str.add(regex_traits::length(__str)), __e, __flags)
}
