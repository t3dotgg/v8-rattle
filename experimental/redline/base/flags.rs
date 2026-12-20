// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/flags.cc, experimental/redline/base/flags.h

use crate::experimental::redline::base::log::Fatal;
use crate::experimental::redline::copies::lib::map::{
    map_string_string_less, op_eq___map_const_iterator_4d8f_ref, op_ne___map_const_iterator_4d8f_ref,
};
use crate::experimental::redline::copies::lib::set::set_string_less;
use crate::imports::{__errno_location, strtod, strtoll};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::pair::pair_const_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::map::__map_const_iterator_4d8f;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__tree::op_eq___tree_const_iterator_string_3d7e_ref;
use crate::src::copies::lib::__utility::pair::{get_0_const_string_string, get_1_const_string_string};

pub unsafe fn ParseInt64(text: string_view, out: *mut isize) -> bool {
    if text.__Cr_empty_const_13357() {
        return false;
    }
    let mut buffer = rt::room!(string);
    string::ctor_string_view_0(&raw mut buffer, text, rt::zeroed!(allocator_i8));
    let _buffer = rt::guard(&raw mut buffer);
    let mut multiplier: isize = 1;
    let last = *string::back(&raw mut buffer);
    if last as u8 == b'k' || last as u8 == b'K' {
        multiplier = 1024;
    } else if last as u8 == b'm' || last as u8 == b'M' {
        multiplier = 1024 * 1024;
    } else if last as u8 == b'g' || last as u8 == b'G' {
        multiplier = 1024 * 1024 * 1024;
    }
    if multiplier != 1 {
        string::pop_back(&raw mut buffer);
    }
    if string::empty(&raw const buffer) {
        return false;
    }
    *__errno_location() = 0;
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let value = strtoll(string::c_str(&raw const buffer), &raw mut end, 0);
    if *__errno_location() != 0 || end.is_null() || *end != 0 {
        return false;
    }
    *out = (value as isize).wrapping_mul(multiplier);
    true
}

impl Flags {
    // static
    pub unsafe fn Parse(ret: *mut Self, argc: i32, argv: *const *const i8, start_index: i32) {
        Self::ctor(ret);
        let _flags = rt::guard(ret);
        let mut only_positional: bool = false;
        for i in start_index..argc {
            let mut arg = string_view::__Cr_new_i8_ptr_1bb49(*argv.offset(i as isize));
            if only_positional || !string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const arg, c"--".as_ptr()) {
                vector_string::__Cr_emplace_back_string_view_ref_string_view_ref_1084_82a06(
                    &raw mut (*ret).positional_,
                    &raw mut arg,
                );
                continue;
            }
            if op_eq_i8_char_traits_i8_1(arg, string_view { __data_: c"--".as_ptr(), __size_: 2 }) {
                only_positional = true;
                continue;
            }
            string_view::__Cr_remove_prefix_usize_12681(&raw mut arg, 2);
            let eq: usize = arg.find(b'=' as i8, 0);
            if eq != usize::MAX {
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_3, string);
                    string::ctor_string_view_0(
                        t_1.p(),
                        arg.__Cr_substr_usize_usize_const_620df(eq.wrapping_add(1), usize::MAX),
                        rt::zeroed!(allocator_i8),
                    );
                    let a_2 = t_1.live();
                    string::ctor_string_view_0(
                        t_3.p(),
                        arg.__Cr_substr_usize_usize_const_620df(0, eq),
                        rt::zeroed!(allocator_i8),
                    );
                    string::__Cr_op_assign_string_ref_7549b(
                        map_string_string_less::op_index(&raw mut (*ret).values_, t_3.live()),
                        a_2,
                    )
                };
            } else if arg.__Cr_size_const_ed89c() > 3
                && string_view::__Cr_starts_with_i8_ptr_const_e23b3(&raw const arg, c"no-".as_ptr())
            {
                {
                    rt::temp!(t_4, string);
                    string::ctor_string_view_0(
                        t_4.p(),
                        arg.__Cr_substr_usize_usize_const_620df(3, usize::MAX),
                        rt::zeroed!(allocator_i8),
                    );
                    string::op_assign_i8_ptr(
                        map_string_string_less::op_index(&raw mut (*ret).values_, t_4.live()),
                        c"false".as_ptr(),
                    )
                };
            } else {
                {
                    rt::temp!(t_5, string);
                    string::ctor_string_view_0(t_5.p(), arg, rt::zeroed!(allocator_i8));
                    string::op_assign_i8_ptr(
                        map_string_string_less::op_index(&raw mut (*ret).values_, t_5.live()),
                        c"true".as_ptr(),
                    )
                };
            }
        }
        _flags.forget();
    }

    pub unsafe fn Has(this: *const Self, mut name: string_view) -> bool {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        op_ne___map_const_iterator_4d8f_ref(
            map_string_string_less::find_string_view_less_0(&raw const (*this).values_, &raw const name),
            map_string_string_less::end(&raw const (*this).values_),
        )
    }

    pub unsafe fn GetString(ret: *mut string, this: *const Self, mut name: string_view, default_value: *mut string) {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_string_string_less::find_string_view_less_0(&raw const (*this).values_, &raw const name);
        if op_eq___map_const_iterator_4d8f_ref(it, map_string_string_less::end(&raw const (*this).values_)) {
            string::__Cr_ctor_string_ref_c350e(ret, default_value);
            return;
        }
        string::__Cr_ctor_string_ref_366d5(
            ret,
            &raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second,
        );
    }

    pub unsafe fn GetInt(this: *const Self, mut name: string_view, default_value: isize) -> isize {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_string_string_less::find_string_view_less_0(&raw const (*this).values_, &raw const name);
        if op_eq___map_const_iterator_4d8f_ref(it, map_string_string_less::end(&raw const (*this).values_)) {
            return default_value;
        }
        let mut value: isize = 0;
        if !ParseInt64(
            string::to_string_view(&raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second),
            &raw mut value,
        ) {
            {
                rt::temp!(t_1, string);
                Fatal(
                    c"Flag --%s expects an integer, got '%s'".as_ptr(),
                    rt::va!(
                        string::c_str({
                            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
                            t_1.live()
                        }),
                        string::c_str(&raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second)
                    ),
                )
            }
        }
        value
    }

    pub unsafe fn GetDouble(this: *const Self, mut name: string_view, default_value: f64) -> f64 {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_string_string_less::find_string_view_less_0(&raw const (*this).values_, &raw const name);
        if op_eq___map_const_iterator_4d8f_ref(it, map_string_string_less::end(&raw const (*this).values_)) {
            return default_value;
        }
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let value = strtod(
            string::c_str(&raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second),
            &raw mut end,
        );
        if end.is_null()
            || *end != 0
            || string::empty(&raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second)
        {
            {
                rt::temp!(t_1, string);
                Fatal(
                    c"Flag --%s expects a number, got '%s'".as_ptr(),
                    rt::va!(
                        string::c_str({
                            string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
                            t_1.live()
                        }),
                        string::c_str(&raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second)
                    ),
                )
            }
        }
        value
    }

    pub unsafe fn GetBool(this: *const Self, mut name: string_view, default_value: bool) -> bool {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_string_string_less::find_string_view_less_0(&raw const (*this).values_, &raw const name);
        if op_eq___map_const_iterator_4d8f_ref(it, map_string_string_less::end(&raw const (*this).values_)) {
            return default_value;
        }
        let v: *const string = &raw const (*__map_const_iterator_4d8f::op_arrow(&raw const it)).second;
        if op_eq_i8_char_traits_i8_allocator_i8(v, c"true".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"1".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"yes".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"on".as_ptr())
        {
            return true;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(v, c"false".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"0".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"no".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(v, c"off".as_ptr())
        {
            return false;
        }
        {
            rt::temp!(t_1, string);
            Fatal(
                c"Flag --%s expects a boolean, got '%s'".as_ptr(),
                rt::va!(
                    string::c_str({
                        string::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator_i8));
                        t_1.live()
                    }),
                    string::c_str(v)
                ),
            )
        }
    }

    pub unsafe fn GetList(ret: *mut vector_string, this: *const Self, name: string_view, separator: i8) {
        *ret = vector_string::__Cr_new_5aa64();
        let _result = rt::guard(ret);
        let mut value = rt::room!(string);
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            Self::GetString(&raw mut value, this, name, t_1.live());
        }
        let _value = rt::guard(&raw mut value);
        let mut start: usize = 0;
        while start <= string::size(&raw const value) {
            let mut end = string::find(&raw const value, separator, start);
            if end == usize::MAX {
                end = string::size(&raw const value);
            }
            if end > start {
                {
                    rt::temp!(t_2, string);
                    string::substr(t_2.p(), &raw const value, start, end.wrapping_sub(start));
                    vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
                }
            }
            start = end.wrapping_add(1);
        }
        _result.forget();
    }

    pub unsafe fn UnusedFlags(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_5aa64();
        let _unused = rt::guard(ret);
        let mut begin_1 = map_string_string_less::begin(&raw const (*this).values_);
        let end_1 = map_string_string_less::end(&raw const (*this).values_);
        while op_ne___map_const_iterator_4d8f_ref(begin_1, end_1) {
            let parts: *const pair_const_string_string = __map_const_iterator_4d8f::op_deref(&raw const begin_1);
            let name: *const string = get_0_const_string_string(parts);
            let value: *const string = get_1_const_string_string(parts);
            if op_eq___tree_const_iterator_string_3d7e_ref(
                set_string_less::find(&raw mut (*(this as *mut Self)).queried_, name),
                set_string_less::end(&raw mut (*(this as *mut Self)).queried_),
            ) {
                vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            }
            __map_const_iterator_4d8f::op_inc(&raw mut begin_1);
        }
        _unused.forget();
    }

    pub unsafe fn ToString(ret: *mut string, this: *const Self) {
        string::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = map_string_string_less::begin(&raw const (*this).values_);
        let end_1 = map_string_string_less::end(&raw const (*this).values_);
        while op_ne___map_const_iterator_4d8f_ref(begin_1, end_1) {
            let parts: *const pair_const_string_string = __map_const_iterator_4d8f::op_deref(&raw const begin_1);
            let name: *const string = get_0_const_string_string(parts);
            let value: *const string = get_1_const_string_string(parts);
            if !string::empty(ret) {
                string::op_add_assign(ret, b' ' as i8);
            }
            string::op_add_assign_i8_ptr(ret, c"--".as_ptr());
            string::op_add_assign_string_ref(ret, name);
            string::op_add_assign(ret, b'=' as i8);
            string::op_add_assign_string_ref(ret, value);
            __map_const_iterator_4d8f::op_inc(&raw mut begin_1);
        }
        for p in rt::each(
            vector_string::__Cr_begin_const_912fb(&raw const (*this).positional_).__i_,
            vector_string::__Cr_end_const_a4519(&raw const (*this).positional_).__i_,
        ) {
            if !string::empty(ret) {
                string::op_add_assign(ret, b' ' as i8);
            }
            string::op_add_assign_string_ref(ret, p);
        }
        _result.forget();
    }
}

// A deliberately small command line parser. Every redline command accepts
// flags of the form "--name=value", "--name" (boolean true) and "--no-name"
// (boolean false). Everything else is a positional argument. "--" ends flag
// parsing. Flags are recorded as strings and converted on access, so a
// command can report unknown flags via UnusedFlags() after it has queried
// everything it understands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags {
    pub values_: map_string_string_less,
    pub queried_: set_string_less,
    pub positional_: vector_string,
}

impl rt::Destroy for Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Flags) { Flags::dtor(this) }
}

impl Flags {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        map_string_string_less::op_assign(&raw mut (*this).values_, &raw mut (*p1).values_);
        set_string_less::op_assign(&raw mut (*this).queried_, &raw mut (*p1).queried_);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).positional_, &raw mut (*p1).positional_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).positional_);
        set_string_less::dtor(&raw mut (*this).queried_);
        map_string_string_less::dtor(&raw mut (*this).values_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_string_less::ctor(&raw mut (*this).values_);
        set_string_less::ctor(&raw mut (*this).queried_);
        (*this).positional_ = vector_string::__Cr_new_5aa64();
    }

    #[inline]
    pub unsafe fn positional(this: *const Self) -> *const vector_string { &raw const (*this).positional_ }
}
