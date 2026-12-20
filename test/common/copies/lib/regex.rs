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

use crate::imports::{__get_classname, __get_collation_name, op_assign_locale_ref};
use crate::lib::__iterator::next::__Cr_next_T_isize_28_0b063;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__locale_dir::collate::collate_i8;
use crate::lib::__locale_dir::ctype::ctype_i8;
use crate::lib::__locale_dir::ctype_base::ctype_base;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr___node_i8;
use crate::lib::__vector::vector::vector_csub_match;
use crate::lib::regex::{
    ECMAScript, __bracket_expression_i8_regex_traits_i8, __empty_state_i8, __end_state_i8, __full_match, __get_grammar,
    __node_i8, __owns_one_state_i8, __throw_regex_error, match_continuous, match_flag_type, match_results,
    op_and_syntax_option_type, op_or, op_or_assign_syntax_option_type_ref, regex, regex_traits_i8, syntax_option_type,
};
use crate::lib::string::basic_string;
use crate::src::copies::lib::__algorithm::find::find___wrap_iter_const_i8_ptr_i8;
use crate::test_::common::copies::lib::__algorithm::search::search___wrap_iter_const_i8_ptr_i8_ptr;

impl regex_traits_i8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        op_assign_locale_ref(&raw mut (*this).__loc_, &raw const (*p1).__loc_);
        (*this).__ct_ = (*p1).__ct_;
        (*this).__col_ = (*p1).__col_;
        this
    }

    #[inline]
    pub unsafe fn lookup_collatename___wrap_iter_const_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
    ) {
        Self::__lookup_collatename___wrap_iter_const_i8_ptr(ret, this, __f, __l, 0);
    }

    #[inline]
    pub unsafe fn lookup_classname___wrap_iter_const_i8_ptr(
        this: *const Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
        __icase: bool,
    ) -> u16 {
        Self::__lookup_classname___wrap_iter_const_i8_ptr(this, __f, __l, __icase, 0)
    }

    pub unsafe fn __lookup_collatename___wrap_iter_const_i8_ptr(
        ret: *mut basic_string<i8>,
        this: *const Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
        p3: i8,
    ) {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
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

    pub unsafe fn __lookup_classname___wrap_iter_const_i8_ptr(
        this: *const Self,
        __f: __wrap_iter<*const i8>,
        __l: __wrap_iter<*const i8>,
        __icase: bool,
        p4: i8,
    ) -> u16 {
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(s, __f, __l, rt::zeroed!(allocator<i8>));
        let _s = rt::guard(s);
        ctype_i8::tolower_i8_ptr(
            (*this).__ct_,
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0),
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0).add(<basic_string<i8>>::__Cr_size_const_a6eef(s)),
        );
        __get_classname(<basic_string<i8>>::__Cr_c_str_const_e0295(s), __icase)
    }
}

impl regex {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        regex_traits_i8::op_assign(&raw mut (*this).__traits_, &raw mut (*p1).__traits_);
        (*this).__flags_ = (*p1).__flags_;
        (*this).__marked_count_ = (*p1).__marked_count_;
        (*this).__loop_count_ = (*p1).__loop_count_;
        (*this).__open_count_ = (*p1).__open_count_;
        <shared_ptr<__empty_state_i8>>::__Cr_op_assign_T_9eac1(&raw mut (*this).__start_, &raw mut (*p1).__start_);
        (*this).__end_ = (*p1).__end_;
        this
    }

    ///     basic_regex(const basic_regex&) = default;
    ///     basic_regex(basic_regex&&) = default;
    #[inline]
    pub unsafe fn ctor_char_traits_i8_allocator_i8(
        this: *mut Self,
        __p: *const basic_string<i8>,
        __f: syntax_option_type,
    ) {
        regex_traits_i8::ctor(&raw mut (*this).__traits_);
        (*this).__flags_ = __f;
        (*this).__marked_count_ = 0;
        (*this).__loop_count_ = 0;
        (*this).__open_count_ = 0;
        (*this).__start_ = <shared_ptr<__empty_state_i8>>::__Cr_new_2f63b();
        (*this).__end_ = std::ptr::null_mut::<__owns_one_state_i8>();
        Self::__init___wrap_iter_const_i8_ptr(
            this,
            <basic_string<i8>>::__Cr_begin_const_a7072(__p),
            <basic_string<i8>>::__Cr_end_const_83253(__p),
        );
    }

    pub unsafe fn __init___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) {
        if __get_grammar((*this).__flags_) == 0 {
            op_or_assign_syntax_option_type_ref(&raw mut (*this).__flags_, ECMAScript);
        }
        let temp = Self::__parse___wrap_iter_const_i8_ptr(this, __first, __last);
        if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
            __throw_regex_error();
        }
    }

    pub unsafe fn __parse___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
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
                __first = Self::__parse_ecma_exp___wrap_iter_const_i8_ptr(this, __first, __last);
            }
            Self::basic => {
                __first = Self::__parse_basic_reg_exp___wrap_iter_const_i8_ptr(this, __first, __last);
            }
            Self::extended | Self::awk => {
                __first = Self::__parse_extended_reg_exp___wrap_iter_const_i8_ptr(this, __first, __last);
            }
            Self::grep => {
                __first = Self::__parse_grep___wrap_iter_const_i8_ptr(this, __first, __last);
            }
            Self::egrep => {
                __first = Self::__parse_egrep___wrap_iter_const_i8_ptr(this, __first, __last);
            }
            _ => {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_basic_reg_exp___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            if *__first.op_deref() as u8 == b'^' {
                Self::__push_l_anchor(this);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __first = Self::__parse_RE_expression___wrap_iter_const_i8_ptr(this, __first, __last);
                if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                    let temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                    if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) && *__first.op_deref() as u8 == b'$' {
                        Self::__push_r_anchor(this);
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    }
                }
            }
            if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __throw_regex_error();
            }
        }
        __first
    }

    pub unsafe fn __parse_extended_reg_exp___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end_;
        let mut temp = Self::__parse_ERE_branch___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            __throw_regex_error();
        }
        __first = temp;
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() as u8 == b'|' {
            let sb = (*this).__end_;
            temp = Self::__parse_ERE_branch___wrap_iter_const_i8_ptr(
                this,
                *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                __last,
            );
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                __throw_regex_error();
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_ERE_branch___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ERE_expression___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            __throw_regex_error();
        }
        loop {
            __first = temp;
            temp = Self::__parse_ERE_expression___wrap_iter_const_i8_ptr(this, __first, __last);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                break;
            }
        }
        __first
    }

    pub unsafe fn __parse_ERE_expression___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let e = (*this).__end_;
        let mexp_begin = (*this).__marked_count_;
        let mut temp = Self::__parse_one_char_or_coll_elem_ERE___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) && !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
            match *temp.op_deref() as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
                b'(' => {
                    Self::__push_begin_marked_subexpression(this);
                    let temp_count = (*this).__marked_count_;
                    (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                    temp = Self::__parse_extended_reg_exp___wrap_iter_const_i8_ptr(
                        this,
                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                        __last,
                    );
                    if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) || *temp.op_deref() as u8 != b')' {
                        __throw_regex_error();
                    }
                    Self::__push_end_marked_subexpression(this, temp_count);
                    (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
                _ => {}
            }
        }
        if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            temp = Self::__parse_ERE_dupl_symbol___wrap_iter_const_i8_ptr(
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

    pub unsafe fn __parse_RE_expression___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        loop {
            let temp = Self::__parse_simple_RE___wrap_iter_const_i8_ptr(this, __first, __last);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_simple_RE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let e = (*this).__end_;
            let mexp_begin = (*this).__marked_count_;
            let temp = Self::__parse_nondupl_RE___wrap_iter_const_i8_ptr(this, __first, __last);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                __first = Self::__parse_RE_dupl_symbol___wrap_iter_const_i8_ptr(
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

    pub unsafe fn __parse_nondupl_RE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = __first;
        __first = Self::__parse_one_char_or_coll_elem_RE___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            temp = Self::__parse_Back_open_paren___wrap_iter_const_i8_ptr(this, __first, __last);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                Self::__push_begin_marked_subexpression(this);
                let temp_count = (*this).__marked_count_;
                __first = Self::__parse_RE_expression___wrap_iter_const_i8_ptr(this, temp, __last);
                temp = Self::__parse_Back_close_paren___wrap_iter_const_i8_ptr(this, __first, __last);
                if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                    __throw_regex_error();
                }
                Self::__push_end_marked_subexpression(this, temp_count);
                __first = temp;
            } else {
                __first = Self::__parse_BACKREF___wrap_iter_const_i8_ptr(this, __first, __last);
            }
        }
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_RE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ORD_CHAR___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            temp = Self::__parse_QUOTED_CHAR___wrap_iter_const_i8_ptr(this, __first, __last);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) && *temp.op_deref() as u8 == b'.' {
                    Self::__push_match_any(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                } else {
                    temp = Self::__parse_bracket_expression___wrap_iter_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_one_char_or_coll_elem_ERE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_ORD_CHAR_ERE___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            temp = Self::__parse_QUOTED_CHAR_ERE___wrap_iter_const_i8_ptr(this, __first, __last);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) && *temp.op_deref() as u8 == b'.' {
                    Self::__push_match_any(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                } else {
                    temp = Self::__parse_bracket_expression___wrap_iter_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first = temp;
        __first
    }

    pub unsafe fn __parse_Back_open_paren___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 && *temp.op_deref() as u8 == b'(' {
                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_close_paren___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 && *temp.op_deref() as u8 == b')' {
                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_open_brace___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 && *temp.op_deref() as u8 == b'{' {
                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_Back_close_brace___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 && *temp.op_deref() as u8 == b'}' {
                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_BACKREF___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last)
                && *__first.op_deref() == 92
                && Self::__test_back_ref(this, *temp.op_deref())
            {
                __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
            }
        }
        __first
    }

    pub unsafe fn __parse_ORD_CHAR___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) && *__first.op_deref() as u8 == b'$' {
                return __first;
            }
            // Not called inside a bracket
            if *__first.op_deref() as u8 == b'.' || *__first.op_deref() == 92 || *__first.op_deref() as u8 == b'[' {
                return __first;
            }
            Self::__push_char(this, *__first.op_deref());
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __first
    }

    pub unsafe fn __parse_ORD_CHAR_ERE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            match *__first.op_deref() as u8 {
                b'^' | b'.' | b'[' | b'$' | b'(' | b'|' | b'*' | b'+' | b'?' | b'{' | b'\\' => {}
                b')' => {
                    if (*this).__open_count_ == 0 {
                        Self::__push_char(this, *__first.op_deref());
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    }
                }
                _ => {
                    Self::__push_char(this, *__first.op_deref());
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_QUOTED_CHAR___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 {
                    match *temp.op_deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' => {
                            Self::__push_char(this, *temp.op_deref());
                            __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                        }
                        _ => {}
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_QUOTED_CHAR_ERE___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                if *__first.op_deref() == 92 {
                    match *temp.op_deref() as u8 {
                        b'^' | b'.' | b'*' | b'[' | b'$' | b'\\' | b'(' | b')' | b'|' | b'+' | b'?' | b'{' | b'}' => {
                            Self::__push_char(this, *temp.op_deref());
                            __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                        }
                        _ => {
                            if __get_grammar((*this).__flags_) == 64 {
                                __first = Self::__parse_awk_escape___wrap_iter_const_i8_ptr(
                                    this,
                                    *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                                    __last,
                                    std::ptr::null_mut::<basic_string<i8>>(),
                                );
                            } else if Self::__test_back_ref(this, *temp.op_deref()) {
                                __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                            }
                        }
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_RE_dupl_symbol___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            if *__first.op_deref() as u8 == b'*' {
                Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            } else {
                let mut temp = Self::__parse_Back_open_brace___wrap_iter_const_i8_ptr(this, __first, __last);
                if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                    let mut min: i32 = 0;
                    __first = temp;
                    temp = Self::__parse_DUP_COUNT___wrap_iter_const_i8_ptr(this, __first, __last, &raw mut min);
                    if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    if *__first.op_deref() as u8 != b',' {
                        temp = Self::__parse_Back_close_brace___wrap_iter_const_i8_ptr(this, __first, __last);
                        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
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
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first); // consume ','
                        let mut max: i32 = -1;
                        __first = Self::__parse_DUP_COUNT___wrap_iter_const_i8_ptr(this, __first, __last, &raw mut max);
                        temp = Self::__parse_Back_close_brace___wrap_iter_const_i8_ptr(this, __first, __last);
                        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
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

    pub unsafe fn __parse_ERE_dupl_symbol___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __s: *mut __owns_one_state_i8,
        __mexp_begin: u32,
        __mexp_end: u32,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let grammar = __get_grammar((*this).__flags_);
            match *__first.op_deref() as u8 {
                b'*' => {
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if grammar == 512
                        && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                        && *__first.op_deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                        Self::__push_nongreedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 0, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'+' => {
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if grammar == 512
                        && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                        && *__first.op_deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                        Self::__push_nongreedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    } else {
                        Self::__push_greedy_inf_repeat(this, 1, __s, __mexp_begin, __mexp_end);
                    }
                }
                b'?' => {
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if grammar == 512
                        && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                        && *__first.op_deref() as u8 == b'?'
                    {
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, false);
                    } else {
                        Self::__push_loop(this, 0, 1, __s, __mexp_begin as usize, __mexp_end as usize, true);
                    }
                }
                b'{' => {
                    let mut min: i32 = 0;
                    let mut temp = Self::__parse_DUP_COUNT___wrap_iter_const_i8_ptr(
                        this,
                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                        __last,
                        &raw mut min,
                    );
                    if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                        __throw_regex_error();
                    }
                    __first = temp;
                    if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    match *__first.op_deref() as u8 {
                        b'}' => {
                            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                            if grammar == 512
                                && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                                && *__first.op_deref() as u8 == b'?'
                            {
                                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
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
                            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                            if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                                __throw_regex_error();
                            }
                            if *__first.op_deref() as u8 == b'}' {
                                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                                if grammar == 512
                                    && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                                    && *__first.op_deref() as u8 == b'?'
                                {
                                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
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
                                temp = Self::__parse_DUP_COUNT___wrap_iter_const_i8_ptr(
                                    this,
                                    __first,
                                    __last,
                                    &raw mut max,
                                );
                                if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                                    __throw_regex_error();
                                }
                                __first = temp;
                                if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) || *__first.op_deref() as u8 != b'}' {
                                    __throw_regex_error();
                                }
                                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                                if max < min {
                                    __throw_regex_error();
                                }
                                if grammar == 512
                                    && !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                                    && *__first.op_deref() as u8 == b'?'
                                {
                                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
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

    pub unsafe fn __parse_bracket_expression___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() as u8 == b'[' {
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __throw_regex_error();
            }
            let mut negate = false;
            if *__first.op_deref() as u8 == b'^' {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                negate = true;
            }
            let ml = Self::__start_matching_list(this, negate);
            // __ml owned by *this
            if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __throw_regex_error();
            }
            if __get_grammar((*this).__flags_) != 512 && *__first.op_deref() as u8 == b']' {
                __bracket_expression_i8_regex_traits_i8::__add_char(ml, b']' as i8);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            __first = Self::__parse_follow_list___wrap_iter_const_i8_ptr(this, __first, __last, ml);
            if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __throw_regex_error();
            }
            if *__first.op_deref() as u8 == b'-' {
                __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'-' as i8);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) || *__first.op_deref() as u8 != b']' {
                __throw_regex_error();
            }
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __first
    }

    pub unsafe fn __parse_follow_list___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            loop {
                let temp = Self::__parse_expression_term___wrap_iter_const_i8_ptr(this, __first, __last, __ml);
                if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                    break;
                }
                __first = temp;
            }
        }
        __first
    }

    pub unsafe fn __parse_expression_term___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() as u8 != b']' {
            let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            rt::local!(start_range, basic_string<i8>);
            <basic_string<i8>>::ctor(start_range);
            let _start_range = rt::guard(start_range);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) && *__first.op_deref() as u8 == b'[' {
                if *temp.op_deref() as u8 == b'=' {
                    return Self::__parse_equivalence_class___wrap_iter_const_i8_ptr(
                        this,
                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                        __last,
                        __ml,
                    );
                } else if *temp.op_deref() as u8 == b':' {
                    return Self::__parse_character_class___wrap_iter_const_i8_ptr(
                        this,
                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                        __last,
                        __ml,
                    );
                } else if *temp.op_deref() as u8 == b'.' {
                    __first = Self::__parse_collating_symbol___wrap_iter_const_i8_ptr(
                        this,
                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                        __last,
                        start_range,
                    );
                }
            }
            let grammar = __get_grammar((*this).__flags_);
            if <basic_string<i8>>::__Cr_empty_const_672c8(start_range) {
                if (grammar == 512 || grammar == 64) && *__first.op_deref() == 92 {
                    if grammar == 512 {
                        __first = Self::__parse_class_escape___wrap_iter_const_i8_ptr(
                            this,
                            *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                            __last,
                            start_range,
                            __ml,
                        );
                    } else {
                        __first = Self::__parse_awk_escape___wrap_iter_const_i8_ptr(
                            this,
                            *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                            __last,
                            start_range,
                        );
                    }
                } else {
                    <basic_string<i8>>::op_assign(start_range, *__first.op_deref());
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
            }
            if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() as u8 != b']' {
                temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last)
                    && *__first.op_deref() as u8 == b'-'
                    && *temp.op_deref() as u8 != b']'
                {
                    // parse a range
                    rt::local!(end_range, basic_string<i8>);
                    <basic_string<i8>>::ctor(end_range);
                    let _end_range = rt::guard(end_range);
                    __first = temp;
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                    if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last)
                        && *__first.op_deref() as u8 == b'['
                        && *temp.op_deref() as u8 == b'.'
                    {
                        __first = Self::__parse_collating_symbol___wrap_iter_const_i8_ptr(
                            this,
                            *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                            __last,
                            end_range,
                        );
                    } else if (grammar == 512 || grammar == 64) && *__first.op_deref() == 92 {
                        if grammar == 512 {
                            __first = Self::__parse_class_escape___wrap_iter_const_i8_ptr(
                                this,
                                *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                                __last,
                                end_range,
                                __ml,
                            );
                        } else {
                            __first = Self::__parse_awk_escape___wrap_iter_const_i8_ptr(
                                this,
                                *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                                __last,
                                end_range,
                            );
                        }
                    } else {
                        <basic_string<i8>>::op_assign(end_range, *__first.op_deref());
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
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

    pub unsafe fn __parse_class_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> __wrap_iter<*const i8> {
        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            __throw_regex_error();
        }
        match *__first.op_deref() as u8 {
            0 => {
                <basic_string<i8>>::op_assign(__str, *__first.op_deref());
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'b' => {
                <basic_string<i8>>::op_assign(__str, 8);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'd' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::digit);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'D' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::digit);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b's' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::space);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'S' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::space);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'w' => {
                __bracket_expression_i8_regex_traits_i8::__add_class(__ml, ctype_base::alnum);
                __bracket_expression_i8_regex_traits_i8::__add_char(__ml, b'_' as i8);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'W' => {
                __bracket_expression_i8_regex_traits_i8::__add_neg_class(__ml, ctype_base::alnum);
                __bracket_expression_i8_regex_traits_i8::__add_neg_char(__ml, b'_' as i8);
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            _ => {}
        }
        __first = Self::__parse_character_escape___wrap_iter_const_i8_ptr(this, __first, __last, __str);
        __first
    }

    pub unsafe fn __parse_awk_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            __throw_regex_error();
        }
        match *__first.op_deref() as u8 {
            b'\\' | b'"' | b'/' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, *__first.op_deref());
                } else {
                    Self::__push_char(this, *__first.op_deref());
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'a' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 7);
                } else {
                    Self::__push_char(this, 7);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'b' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 8);
                } else {
                    Self::__push_char(this, 8);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'f' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xC);
                } else {
                    Self::__push_char(this, 0xC);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'n' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xA);
                } else {
                    Self::__push_char(this, 0xA);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'r' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xD);
                } else {
                    Self::__push_char(this, 0xD);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b't' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 9);
                } else {
                    Self::__push_char(this, 9);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            b'v' => {
                if !__str.is_null() {
                    <basic_string<i8>>::op_assign(__str, 0xB);
                } else {
                    Self::__push_char(this, 0xB);
                }
                return *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
            _ => {}
        }
        if b'0' as i8 <= *__first.op_deref() && *__first.op_deref() <= b'7' as i8 {
            let mut val = (*__first.op_deref() as u32).wrapping_sub(b'0' as u32);
            if !__Cr_op_eq_T_T_1f82b::<i8>(*__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first), __last)
                && (b'0' as i8 <= *__first.op_deref() && *__first.op_deref() <= b'7' as i8)
            {
                val = 8u32.wrapping_mul(val).wrapping_add(*__first.op_deref() as u32).wrapping_sub(b'0' as u32);
                if !__Cr_op_eq_T_T_1f82b::<i8>(*__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first), __last)
                    && (b'0' as i8 <= *__first.op_deref() && *__first.op_deref() <= b'7' as i8)
                {
                    val = 8u32
                        .wrapping_mul(val)
                        .wrapping_add(
                            *__wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut __first, 0).op_deref()
                                as u32,
                        )
                        .wrapping_sub(b'0' as u32);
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

    pub unsafe fn __parse_equivalence_class___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> __wrap_iter<*const i8> {
        // Found [=
        //   This means =] must exist
        let mut equal_close: [i8; 2] = [b'=' as i8, b']' as i8];
        let temp = search___wrap_iter_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut equal_close as *mut i8,
            (&raw mut equal_close as *mut i8).add(2),
        );
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [= ... =]
        let mut collate_name = rt::room!(basic_string<i8>);
        regex_traits_i8::lookup_collatename___wrap_iter_const_i8_ptr(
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
        __first = __Cr_next_T_isize_28_0b063::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_character_class___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __ml: *mut __bracket_expression_i8_regex_traits_i8,
    ) -> __wrap_iter<*const i8> {
        // Found [:
        //   This means :] must exist
        let mut colon_close: [i8; 2] = [b':' as i8, b']' as i8];
        let temp = search___wrap_iter_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut colon_close as *mut i8,
            (&raw mut colon_close as *mut i8).add(2),
        );
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [: ... :]
        let class_type = regex_traits_i8::lookup_classname___wrap_iter_const_i8_ptr(
            &raw const (*this).__traits_,
            __first,
            temp,
            op_and_syntax_option_type((*this).__flags_, 1) != 0,
        );
        if class_type == 0 {
            __throw_regex_error();
        }
        __bracket_expression_i8_regex_traits_i8::__add_class(__ml, class_type);
        __first = __Cr_next_T_isize_28_0b063::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_collating_symbol___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __col_sym: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        // Found [.
        //   This means .] must exist
        let mut dot_close: [i8; 2] = [b'.' as i8, b']' as i8];
        let temp = search___wrap_iter_const_i8_ptr_i8_ptr(
            __first,
            __last,
            &raw mut dot_close as *mut i8,
            (&raw mut dot_close as *mut i8).add(2),
        );
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
            __throw_regex_error();
        }
        // [__first, __temp) contains all text in [. ... .]
        {
            rt::temp!(t_1, basic_string<i8>);
            regex_traits_i8::lookup_collatename___wrap_iter_const_i8_ptr(
                t_1.p(),
                &raw const (*this).__traits_,
                __first,
                temp,
            );
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(__col_sym, t_1.live());
        }
        match <basic_string<i8>>::__Cr_size_const_a6eef(__col_sym) {
            1 | 2 => {}
            _ => {
                __throw_regex_error();
            }
        }
        __first = __Cr_next_T_isize_28_0b063::<i8>(temp, 2);
        __first
    }

    pub unsafe fn __parse_DUP_COUNT___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __c: *mut i32,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut val = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 10);
            if val != -1 {
                *__c = val;
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && {
                    val = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 10);
                    val
                } != -1
                {
                    if *__c >= i32::MAX / 10 {
                        __throw_regex_error();
                    }
                    *__c = (*__c).wrapping_mul(10);
                    *__c = (*__c).wrapping_add(val);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_ecma_exp___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end_;
        let mut temp = Self::__parse_alternative___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            Self::__push_empty(this);
        }
        __first = temp;
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() as u8 == b'|' {
            let sb = (*this).__end_;
            temp = Self::__parse_alternative___wrap_iter_const_i8_ptr(
                this,
                *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first),
                __last,
            );
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_alternative___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        loop {
            let temp = Self::__parse_term___wrap_iter_const_i8_ptr(this, __first, __last);
            if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                break;
            }
            __first = temp;
        }
        __first
    }

    pub unsafe fn __parse_term___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let mut temp = Self::__parse_assertion___wrap_iter_const_i8_ptr(this, __first, __last);
        if __Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
            let e = (*this).__end_;
            let mexp_begin = (*this).__marked_count_;
            temp = Self::__parse_atom___wrap_iter_const_i8_ptr(this, __first, __last);
            if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __first) {
                __first = Self::__parse_ERE_dupl_symbol___wrap_iter_const_i8_ptr(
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

    pub unsafe fn __parse_assertion___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            match *__first.op_deref() as u8 {
                b'^' => {
                    Self::__push_l_anchor(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'$' => {
                    Self::__push_r_anchor(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'\\' => {
                    let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                    if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last) {
                        if *temp.op_deref() as u8 == b'b' {
                            Self::__push_word_boundary(this, false);
                            __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                        } else if *temp.op_deref() as u8 == b'B' {
                            Self::__push_word_boundary(this, true);
                            __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp);
                        }
                    }
                }
                b'(' => {
                    let mut temp_2 = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                    if !__Cr_op_eq_T_T_1f82b::<i8>(temp_2, __last) && *temp_2.op_deref() as u8 == b'?' {
                        if !__Cr_op_eq_T_T_1f82b::<i8>(
                            *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp_2),
                            __last,
                        ) {
                            match *temp_2.op_deref() as u8 {
                                b'=' => {
                                    rt::local!(exp, Self);
                                    Self::ctor(exp);
                                    let _exp = rt::guard(exp);
                                    (*exp).__flags_ = (*this).__flags_;
                                    temp_2 = Self::__parse___wrap_iter_const_i8_ptr(
                                        exp,
                                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp_2),
                                        __last,
                                    );
                                    let mexp = (*exp).__marked_count_;
                                    Self::__push_lookahead(this, exp, false, (*this).__marked_count_);
                                    (*this).__marked_count_ = (*this).__marked_count_.wrapping_add(mexp);
                                    if __Cr_op_eq_T_T_1f82b::<i8>(temp_2, __last) || *temp_2.op_deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp_2);
                                }
                                b'!' => {
                                    rt::local!(exp_2, Self);
                                    Self::ctor(exp_2);
                                    let _exp_2 = rt::guard(exp_2);
                                    (*exp_2).__flags_ = (*this).__flags_;
                                    temp_2 = Self::__parse___wrap_iter_const_i8_ptr(
                                        exp_2,
                                        *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp_2),
                                        __last,
                                    );
                                    let mexp_2 = (*exp_2).__marked_count_;
                                    Self::__push_lookahead(this, exp_2, true, (*this).__marked_count_);
                                    (*this).__marked_count_ = (*this).__marked_count_.wrapping_add(mexp_2);
                                    if __Cr_op_eq_T_T_1f82b::<i8>(temp_2, __last) || *temp_2.op_deref() as u8 != b')' {
                                        __throw_regex_error();
                                    }
                                    __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp_2);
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

    pub unsafe fn __parse_atom___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            match *__first.op_deref() as u8 {
                b'.' => {
                    Self::__push_match_any_but_newline(this);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'\\' => {
                    __first = Self::__parse_atom_escape___wrap_iter_const_i8_ptr(this, __first, __last);
                }
                b'[' => {
                    __first = Self::__parse_bracket_expression___wrap_iter_const_i8_ptr(this, __first, __last);
                }
                b'(' => {
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    let mut temp = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                    if !__Cr_op_eq_T_T_1f82b::<i8>(temp, __last)
                        && *__first.op_deref() as u8 == b'?'
                        && *temp.op_deref() as u8 == b':'
                    {
                        (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                        __first = Self::__parse_ecma_exp___wrap_iter_const_i8_ptr(
                            this,
                            *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut temp),
                            __last,
                        );
                        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) || *__first.op_deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    } else {
                        Self::__push_begin_marked_subexpression(this);
                        let temp_count = (*this).__marked_count_;
                        (*this).__open_count_ = (*this).__open_count_.wrapping_add(1);
                        __first = Self::__parse_ecma_exp___wrap_iter_const_i8_ptr(this, __first, __last);
                        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) || *__first.op_deref() as u8 != b')' {
                            __throw_regex_error();
                        }
                        Self::__push_end_marked_subexpression(this, temp_count);
                        (*this).__open_count_ = (*this).__open_count_.wrapping_sub(1);
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    }
                }
                b'*' | b'+' | b'?' | b'{' => {
                    __throw_regex_error();
                }
                _ => {
                    __first = Self::__parse_pattern_character___wrap_iter_const_i8_ptr(this, __first, __last);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_atom_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) && *__first.op_deref() == 92 {
            let t1 = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
            if __Cr_op_eq_T_T_1f82b::<i8>(t1, __last) {
                __throw_regex_error();
            }
            let mut t2 = Self::__parse_decimal_escape___wrap_iter_const_i8_ptr(this, t1, __last);
            if !__Cr_op_eq_T_T_1f82b::<i8>(t2, t1) {
                __first = t2;
            } else {
                t2 = Self::__parse_character_class_escape___wrap_iter_const_i8_ptr(this, t1, __last);
                if !__Cr_op_eq_T_T_1f82b::<i8>(t2, t1) {
                    __first = t2;
                } else {
                    t2 = Self::__parse_character_escape___wrap_iter_const_i8_ptr(
                        this,
                        t1,
                        __last,
                        std::ptr::null_mut::<basic_string<i8>>(),
                    );
                    if !__Cr_op_eq_T_T_1f82b::<i8>(t2, t1) {
                        __first = t2;
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_decimal_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            if *__first.op_deref() as u8 == b'0' {
                Self::__push_char(this, 0);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            } else if b'1' as i8 <= *__first.op_deref() && *__first.op_deref() <= b'9' as i8 {
                let mut v = (*__first.op_deref() as u32).wrapping_sub(b'0' as u32);
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last)
                    && b'0' as i8 <= *__first.op_deref()
                    && *__first.op_deref() <= b'9' as i8
                {
                    if v >= u32::MAX / 10 {
                        __throw_regex_error();
                    }
                    v = 10u32.wrapping_mul(v).wrapping_add(*__first.op_deref() as u32).wrapping_sub(b'0' as u32);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                if v == 0 || v > Self::mark_count(this) {
                    __throw_regex_error();
                }
                Self::__push_back_ref(this, v as i32);
            }
        }
        __first
    }

    pub unsafe fn __parse_character_class_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut ml = std::ptr::null_mut::<__bracket_expression_i8_regex_traits_i8>();
            match *__first.op_deref() as u8 {
                b'd' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::digit);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'D' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::digit);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b's' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::space);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'S' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::space);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'w' => {
                    ml = Self::__start_matching_list(this, false);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::alnum);
                    __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'_' as i8);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'W' => {
                    ml = Self::__start_matching_list(this, true);
                    __bracket_expression_i8_regex_traits_i8::__add_class(ml, ctype_base::alnum);
                    __bracket_expression_i8_regex_traits_i8::__add_char(ml, b'_' as i8);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                _ => {}
            }
        }
        __first
    }

    pub unsafe fn __parse_character_escape___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __str: *mut basic_string<i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            let mut t = __wrap_iter::<*const i8>::new();
            let mut sum: u32 = 0;
            let mut hd: i32 = 0;
            let on_3 = *__first.op_deref() as u8;
            match on_3 {
                b'f' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xC);
                    } else {
                        Self::__push_char(this, 0xC);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'n' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xA);
                    } else {
                        Self::__push_char(this, 0xA);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'r' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xD);
                    } else {
                        Self::__push_char(this, 0xD);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b't' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 9);
                    } else {
                        Self::__push_char(this, 9);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'v' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0xB);
                    } else {
                        Self::__push_char(this, 0xB);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'c' => {
                    t = __Cr_next_T_isize_28_0b063::<i8>(__first, 1);
                    if !__Cr_op_eq_T_T_1f82b::<i8>(*&raw mut t, __last) {
                        if (b'A' as i8 <= *t.op_deref() && *t.op_deref() <= b'Z' as i8)
                            || (b'a' as i8 <= *t.op_deref() && *t.op_deref() <= b'z' as i8)
                        {
                            if !__str.is_null() {
                                <basic_string<i8>>::op_assign(__str, (*t.op_deref() as i32 % 32) as i8);
                            } else {
                                Self::__push_char(this, (*t.op_deref() as i32 % 32) as i8);
                            }
                            __first = *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut t);
                        } else {
                            __throw_regex_error();
                        }
                    } else {
                        __throw_regex_error();
                    }
                }
                b'u' | b'x' => {
                    if on_3 == b'u' {
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                        if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                            __throw_regex_error();
                        }
                        hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 16);
                        if hd == -1 {
                            __throw_regex_error();
                        }
                        sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    if __Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                        __throw_regex_error();
                    }
                    hd = regex_traits_i8::value(&raw const (*this).__traits_, *__first.op_deref(), 16);
                    if hd == -1 {
                        __throw_regex_error();
                    }
                    sum = 16u32.wrapping_mul(sum).wrapping_add(hd as u32);
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, sum as i8);
                    } else {
                        Self::__push_char(this, sum as i8);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                b'0' => {
                    if !__str.is_null() {
                        <basic_string<i8>>::op_assign(__str, 0);
                    } else {
                        Self::__push_char(this, 0);
                    }
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
                _ => {
                    if !regex_traits_i8::isctype(&raw const (*this).__traits_, *__first.op_deref(), ctype_base::alnum) {
                        if !__str.is_null() {
                            <basic_string<i8>>::op_assign(__str, *__first.op_deref());
                        } else {
                            Self::__push_char(this, *__first.op_deref());
                        }
                        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                    } else {
                        __throw_regex_error();
                    }
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_pattern_character___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            match *__first.op_deref() as u8 {
                b'^' | b'$' | b'\\' | b'.' | b'*' | b'+' | b'?' | b'(' | b')' | b'[' | b']' | b'{' | b'}' | b'|' => {}
                _ => {
                    Self::__push_char(this, *__first.op_deref());
                    __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
                }
            }
        }
        __first
    }

    pub unsafe fn __parse_grep___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end_;
        let mut t1 = find___wrap_iter_const_i8_ptr_i8(__first, __last, b'\n' as i8);
        if !__Cr_op_eq_T_T_1f82b::<i8>(t1, __first) {
            Self::__parse_basic_reg_exp___wrap_iter_const_i8_ptr(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            t1 = find___wrap_iter_const_i8_ptr_i8(__first, __last, b'\n' as i8);
            let sb = (*this).__end_;
            if !__Cr_op_eq_T_T_1f82b::<i8>(t1, __first) {
                Self::__parse_basic_reg_exp___wrap_iter_const_i8_ptr(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
        }
        __first
    }

    pub unsafe fn __parse_egrep___wrap_iter_const_i8_ptr(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*const i8> {
        let sa = (*this).__end_;
        let mut t1 = find___wrap_iter_const_i8_ptr_i8(__first, __last, b'\n' as i8);
        if !__Cr_op_eq_T_T_1f82b::<i8>(t1, __first) {
            Self::__parse_extended_reg_exp___wrap_iter_const_i8_ptr(this, __first, t1);
        } else {
            Self::__push_empty(this);
        }
        __first = t1;
        if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            t1 = find___wrap_iter_const_i8_ptr_i8(__first, __last, b'\n' as i8);
            let sb = (*this).__end_;
            if !__Cr_op_eq_T_T_1f82b::<i8>(t1, __first) {
                Self::__parse_extended_reg_exp___wrap_iter_const_i8_ptr(this, __first, t1);
            } else {
                Self::__push_empty(this);
            }
            Self::__push_alternation(this, sa, sb);
            __first = t1;
            if !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
            }
        }
        __first
    }
}

#[inline]
pub unsafe fn regex_search_87e8(
    __first: *const i8,
    __last: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    regex::__search_allocator_csub_match(__e, __first, __last, __m, __flags)
}

#[inline]
pub unsafe fn regex_search_i8_8c67(
    __str: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    regex::__search_allocator_csub_match(__e, __str, __str.add(regex_traits_i8::length(__str)), __m, __flags)
}

#[inline]
pub unsafe fn regex_search_i8_regex_traits_i8(__str: *const i8, __e: *const regex, __flags: match_flag_type) -> bool {
    let mut m = match_results::<*const i8>::__Cr_new_2ab3a();
    let _m = rt::guard(&raw mut m);
    regex_search_i8_8c67(__str, &raw mut m, __e, __flags)
}

// regex_match

pub unsafe fn regex_match_const_i8_ptr_5b08(
    __first: *const i8,
    __last: *const i8,
    __m: *mut match_results<*const i8>,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut r = regex_search_87e8(__first, __last, __m, __e, op_or(op_or(__flags, match_continuous), __full_match));
    if r {
        r = !(*match_results::<*const i8>::suffix(__m)).matched;
        if !r {
            vector_csub_match::__Cr_clear_b473f(&raw mut (*__m).__matches_);
        }
    }
    r
}

#[inline]
pub unsafe fn regex_match_const_i8_ptr_i8_regex_traits_i8(
    __first: *const i8,
    __last: *const i8,
    __e: *const regex,
    __flags: match_flag_type,
) -> bool {
    let mut m = match_results::<*const i8>::__Cr_new_2ab3a();
    let _m = rt::guard(&raw mut m);
    regex_match_const_i8_ptr_5b08(__first, __last, &raw mut m, __e, __flags)
}

#[inline]
pub unsafe fn regex_match_i8_regex_traits_i8(__str: *const i8, __e: *const regex, __flags: match_flag_type) -> bool {
    regex_match_const_i8_ptr_i8_regex_traits_i8(__str, __str.add(regex_traits_i8::length(__str)), __e, __flags)
}
