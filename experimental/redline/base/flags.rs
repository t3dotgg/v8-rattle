// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/flags.cc, experimental/redline/base/flags.h

use crate::experimental::redline::base::log::Fatal;
use crate::imports::{__errno_location, strtod, strtoll};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __tree_const_iterator_717c, __tree_node_string_void_ptr,
};
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_const_string_const_string};
use crate::lib::__vector::vector::vector_string;
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_const_string_const_string_less,
};
use crate::lib::set::set_string_less;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::opaque::__value_type_const_string_const_string;

/// Parses an integer with an optional size suffix (k, m, g). Returns false
/// on malformed input.
pub unsafe fn ParseInt64(text: basic_string_view<i8, char_traits_i8>, out: *mut isize) -> bool {
    if text.empty() {
        return false;
    }
    rt::local!(buffer, basic_string<i8>);
    <basic_string<i8>>::ctor_string_view_0(buffer, text, rt::zeroed!(allocator<i8>));
    let _buffer = rt::guard(buffer);
    let mut multiplier: isize = 1;
    let last = *<basic_string<i8>>::back(buffer);
    if last as u8 == b'k' || last as u8 == b'K' {
        multiplier = 1024;
    } else if last as u8 == b'm' || last as u8 == b'M' {
        multiplier = 1024 * 1024;
    } else if last as u8 == b'g' || last as u8 == b'G' {
        multiplier = 1024 * 1024 * 1024;
    }
    if multiplier != 1 {
        <basic_string<i8>>::pop_back(buffer);
    }
    if <basic_string<i8>>::__Cr_empty_const_672c8(buffer) {
        return false;
    }
    *__errno_location() = 0;
    let mut end: *mut i8 = std::ptr::null_mut::<i8>();
    let value = strtoll(<basic_string<i8>>::__Cr_c_str_const_e0295(buffer), &raw mut end, 0);
    if *__errno_location() != 0 || end.is_null() || *end != 0 {
        return false;
    }
    *out = (value as isize).wrapping_mul(multiplier);
    true
}

impl Flags {
    /// Parses argv[start_index..argc).
    pub unsafe fn Parse(ret: *mut Self, argc: i32, argv: *const *const i8, start_index: i32) {
        Self::ctor(ret);
        let _flags = rt::guard(ret);
        let mut only_positional = false;
        for i in start_index..argc {
            let mut arg = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*argv.offset(i as isize));
            if only_positional || !arg.__Cr_starts_with_i8_ptr_const_e23b3(c"--".as_ptr()) {
                vector_string::emplace_back_string_view_ref_1091(&raw mut (*ret).positional_, &raw mut arg);
                continue;
            }
            if op_eq_i8_char_traits_i8_1(
                arg,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"--".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ) {
                only_positional = true;
                continue;
            }
            basic_string_view::<i8, char_traits_i8>::remove_prefix(&raw mut arg, 2);
            let eq = arg.find(b'=' as i8, 0);
            if eq != usize::MAX {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(
                        t_1.p(),
                        arg.__Cr_substr_usize_usize_const_620df(eq.wrapping_add(1), usize::MAX),
                        rt::zeroed!(allocator<i8>),
                    );
                    let a_2 = t_1.live();
                    <basic_string<i8>>::ctor_string_view_0(
                        t_3.p(),
                        arg.__Cr_substr_usize_usize_const_620df(0, eq),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                        map_const_string_const_string_less::__Cr_op_index_string_ref_be01f(
                            &raw mut (*ret).values_,
                            t_3.live(),
                        ),
                        a_2,
                    );
                }
            } else if arg.size() > 3 && arg.__Cr_starts_with_i8_ptr_const_e23b3(c"no-".as_ptr()) {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(
                        t_4.p(),
                        arg.__Cr_substr_usize_usize_const_620df(3, usize::MAX),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::op_assign_i8_ptr(
                        map_const_string_const_string_less::__Cr_op_index_string_ref_be01f(
                            &raw mut (*ret).values_,
                            t_4.live(),
                        ),
                        c"false".as_ptr(),
                    );
                }
            } else {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    <basic_string<i8>>::ctor_string_view_0(t_5.p(), arg, rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::op_assign_i8_ptr(
                        map_const_string_const_string_less::__Cr_op_index_string_ref_be01f(
                            &raw mut (*ret).values_,
                            t_5.live(),
                        ),
                        c"true".as_ptr(),
                    );
                }
            }
        }
        core::mem::forget(_flags);
    }

    pub unsafe fn Has(this: *const Self, mut name: basic_string_view<i8, char_traits_i8>) -> bool {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            map_const_string_const_string_less::find_string_view_ref_const_1404(
                &raw const (*this).values_,
                &raw const name,
            ),
            map_const_string_const_string_less::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw const (*this).values_),
        )
    }

    pub unsafe fn GetString(
        ret: *mut basic_string<i8>,
        this: *const Self,
        mut name: basic_string_view<i8, char_traits_i8>,
        default_value: *mut basic_string<i8>,
    ) {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_const_string_const_string_less::find_string_view_ref_const_1404(
            &raw const (*this).values_,
            &raw const name,
        );
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            it,
            map_const_string_const_string_less::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw const (*this).values_),
        ) {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, default_value);
            return;
        }
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(&raw const it))
                .second,
        );
    }

    pub unsafe fn GetInt(
        this: *const Self,
        mut name: basic_string_view<i8, char_traits_i8>,
        default_value: isize,
    ) -> isize {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_const_string_const_string_less::find_string_view_ref_const_1404(
            &raw const (*this).values_,
            &raw const name,
        );
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            it,
            map_const_string_const_string_less::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw const (*this).values_),
        ) {
            return default_value;
        }
        let mut value: isize = 0;
        if !ParseInt64(
            <basic_string<i8>>::to_string_view(
                &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second,
            ),
            &raw mut value,
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Fatal(
                    c"Flag --%s expects an integer, got '%s'".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        }),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(
                            &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                                &raw const it
                            ))
                            .second
                        )
                    ),
                )
            }
        }
        value
    }

    pub unsafe fn GetDouble(
        this: *const Self,
        mut name: basic_string_view<i8, char_traits_i8>,
        default_value: f64,
    ) -> f64 {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_const_string_const_string_less::find_string_view_ref_const_1404(
            &raw const (*this).values_,
            &raw const name,
        );
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            it,
            map_const_string_const_string_less::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw const (*this).values_),
        ) {
            return default_value;
        }
        let mut end: *mut i8 = std::ptr::null_mut::<i8>();
        let value = strtod(
            <basic_string<i8>>::__Cr_c_str_const_e0295(
                &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second,
            ),
            &raw mut end,
        );
        if end.is_null()
            || *end != 0
            || <basic_string<i8>>::__Cr_empty_const_672c8(
                &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                    &raw const it,
                ))
                .second,
            )
        {
            {
                rt::temp!(t_1, basic_string<i8>);
                Fatal(
                    c"Flag --%s expects a number, got '%s'".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            <basic_string<i8>>::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
                            t_1.live()
                        }),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(
                            &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(
                                &raw const it
                            ))
                            .second
                        )
                    ),
                )
            }
        }
        value
    }

    pub unsafe fn GetBool(
        this: *const Self,
        mut name: basic_string_view<i8, char_traits_i8>,
        default_value: bool,
    ) -> bool {
        set_string_less::emplace_string_view_ref(&raw mut (*(this as *mut Self)).queried_, &raw mut name);
        let it = map_const_string_const_string_less::find_string_view_ref_const_1404(
            &raw const (*this).values_,
            &raw const name,
        );
        if __Cr_op_eq_T_T_70eaf::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(
            it,
            map_const_string_const_string_less::end_const::<
                __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
            >(&raw const (*this).values_),
        ) {
            return default_value;
        }
        let v =
            &raw const (*__map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_arrow_const_d574b(&raw const it))
                .second;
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
            rt::temp!(t_1, basic_string<i8>);
            Fatal(
                c"Flag --%s expects a boolean, got '%s'".as_ptr(),
                rt::va!(
                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                        <basic_string<i8>>::ctor_string_view_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
                        t_1.live()
                    }),
                    <basic_string<i8>>::__Cr_c_str_const_e0295(v)
                ),
            )
        }
    }

    /// Splits a flag value on `separator`, dropping empty pieces.
    pub unsafe fn GetList(
        ret: *mut vector_string,
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        separator: i8,
    ) {
        *ret = vector_string::new();
        let _result = rt::guard(ret);
        rt::local!(value, basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            Self::GetString(value, this, name, t_1.live());
        }
        let _value = rt::guard(value);
        let mut start: usize = 0;
        while start <= <basic_string<i8>>::__Cr_size_const_a6eef(value) {
            let mut end = <basic_string<i8>>::find(value, separator, start);
            if end == usize::MAX {
                end = <basic_string<i8>>::__Cr_size_const_a6eef(value);
            }
            if end > start {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                        t_2.p(),
                        value,
                        start,
                        end.wrapping_sub(start),
                    );
                    vector_string::__Cr_push_back_string_ref_206d1(ret, t_2.live());
                }
            }
            start = end.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    /// Flags that were given but never queried through one of the getters.
    pub unsafe fn UnusedFlags(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _unused = rt::guard(ret);
        let mut begin_1 = map_const_string_const_string_less::begin_const::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(&raw const (*this).values_);
        let end_1 = map_const_string_const_string_less::end_const::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(&raw const (*this).values_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(begin_1, end_1)
        {
            let parts =
                __map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
            if __Cr_op_eq_T_T_750d1::<basic_string<i8>, __tree_node_string_void_ptr>(
                set_string_less::find_string_ref(&raw mut (*(this as *mut Self)).queried_, name),
                set_string_less::__Cr_end_f4c17::<__tree_node_string_void_ptr>(
                    &raw mut (*(this as *mut Self)).queried_,
                ),
            ) {
                vector_string::__Cr_push_back_string_ref_ccded(ret, name);
            }
            __map_const_iterator::<__tree_const_iterator_717c>::op_inc(&raw mut begin_1);
        }
        core::mem::forget(_unused);
    }

    /// Human readable rendering of all flags (for logs and event files).
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        let mut begin_1 = map_const_string_const_string_less::begin_const::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(&raw const (*this).values_);
        let end_1 = map_const_string_const_string_less::end_const::<
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(&raw const (*this).values_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            basic_string<i8>,
            __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
        >(begin_1, end_1)
        {
            let parts =
                __map_const_iterator::<__tree_const_iterator_717c>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let name = __Cr_get_T_604_b0417::<basic_string<i8>, basic_string<i8>>(parts);
            let value = __Cr_get_T_604_94f2d::<basic_string<i8>, basic_string<i8>>(parts);
            if !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
                <basic_string<i8>>::op_add_assign(ret, b' ' as i8);
            }
            <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"--".as_ptr());
            <basic_string<i8>>::op_add_assign_string_ref(ret, name);
            <basic_string<i8>>::op_add_assign(ret, b'=' as i8);
            <basic_string<i8>>::op_add_assign_string_ref(ret, value);
            __map_const_iterator::<__tree_const_iterator_717c>::op_inc(&raw mut begin_1);
        }
        for p in rt::each(
            vector_string::begin_const(&raw const (*this).positional_).__i_,
            vector_string::end_const(&raw const (*this).positional_).__i_,
        ) {
            if !<basic_string<i8>>::__Cr_empty_const_672c8(ret) {
                <basic_string<i8>>::op_add_assign(ret, b' ' as i8);
            }
            <basic_string<i8>>::op_add_assign_string_ref(ret, p);
        }
        core::mem::forget(_result);
    }
}

/// A deliberately small command line parser. Every redline command accepts
/// flags of the form "--name=value", "--name" (boolean true) and "--no-name"
/// (boolean false). Everything else is a positional argument. "--" ends flag
/// parsing. Flags are recorded as strings and converted on access, so a
/// command can report unknown flags via UnusedFlags() after it has queried
/// everything it understands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flags {
    pub values_: map_const_string_const_string_less,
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
        map_const_string_const_string_less::op_assign_map_string_string_less_ref(
            &raw mut (*this).values_,
            &raw mut (*p1).values_,
        );
        set_string_less::__Cr_op_assign_T_027f1(&raw mut (*this).queried_, &raw mut (*p1).queried_);
        vector_string::__Cr_op_assign_vector_string_ref_03688(&raw mut (*this).positional_, &raw mut (*p1).positional_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_string::__Cr_dtor_617c0(&raw mut (*this).positional_);
        set_string_less::__Cr_dtor_f64a5(&raw mut (*this).queried_);
        map_const_string_const_string_less::__Cr_dtor_66949(&raw mut (*this).values_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_const_string_const_string_less::ctor(&raw mut (*this).values_);
        set_string_less::ctor(&raw mut (*this).queried_);
        (*this).positional_ = vector_string::new();
    }

    #[inline]
    pub unsafe fn positional(this: *const Self) -> *const vector_string { &raw const (*this).positional_ }
}
