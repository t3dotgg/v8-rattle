// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg_store.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__format::format_arg::{
    __arg_t, __arg_t_, __basic_format_arg_value_format_context, __packed_arg_t_bits, basic_format_arg_format_context,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::shared::copies::lib::__iterator::access::begin_const_i8_1;

// Pseudo constuctor for basic_format_arg
//
// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
// [format.arg]/4-6
pub unsafe fn __create_format_arg_format_context_const_i8_array(
    __value: *const [i8; 1],
) -> basic_format_arg_format_context {
    let arg: __arg_t = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    let pbegin = begin_const_i8_1(__value);
    let pzero = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(pbegin, 1, 0);
    rt::check!(!pzero.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"format_arg_store.h:204: libc++ Hardening assertion __pzero != nullptr failed: formatting a non-null-terminated array\n".as_ptr()));
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(string_view::new_i8_ptr_usize(
            pbegin,
            rt::ptr_diff(pzero, pbegin) as usize,
        )),
    )
}

pub unsafe fn __create_format_arg_format_context_string(__value: *mut string) -> basic_format_arg_format_context {
    let arg: __arg_t = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(string_view::new_i8_ptr_usize(
            string::data(__value),
            string::size(__value),
        )),
    )
}

pub unsafe fn __create_format_arg_format_context_string_view(__value: string_view) -> basic_format_arg_format_context {
    let arg: __arg_t = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(string_view::new_i8_ptr_usize(
            __value.__Cr_data_const_6cc5d(),
            __value.__Cr_size_const_ed89c(),
        )),
    )
}

pub unsafe fn __create_packed_storage_format_context_const_i8_array(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *const [i8; 1],
) {
    let mut shift: i32 = 0;
    __create_packed_storage_format_context_const_i8_array_Lambda::call(
        &__create_packed_storage_format_context_const_i8_array_Lambda {
            __args,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __create_packed_storage_format_context_const_i8_array_Lambda {
    pub __args: *const [i8; 1],
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

impl __create_packed_storage_format_context_const_i8_array_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_format_context_const_i8_array((*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type_ as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type_ as usize;
        }
        *(*this).__shift = (*(*this).__shift as u32).wrapping_add(__packed_arg_t_bits) as i32;
        let v_1 = *(*this).__values;
        *(*this).__values = v_1.add(1);
        *v_1 = arg.__value_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __packed_format_arg_store_format_context_1 {
    pub __values_: [__basic_format_arg_value_format_context; 1],
    pub __types_: usize,
}

impl __packed_format_arg_store_format_context_1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __values_: {
                let mut v_1 = rt::room!([__basic_format_arg_value_format_context; 1]);
                rt::construct_array(&raw mut v_1 as *mut __basic_format_arg_value_format_context, 1usize, |e_2| {
                    *e_2 = __basic_format_arg_value_format_context::new()
                });
                v_1
            },
            __types_: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __packed_format_arg_store_format_context_2 {
    pub __values_: [__basic_format_arg_value_format_context; 2],
    pub __types_: usize,
}

impl __packed_format_arg_store_format_context_2 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __values_: {
                let mut v_1 = rt::room!([__basic_format_arg_value_format_context; 2]);
                rt::construct_array(&raw mut v_1 as *mut __basic_format_arg_value_format_context, 2usize, |e_2| {
                    *e_2 = __basic_format_arg_value_format_context::new()
                });
                v_1
            },
            __types_: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store_format_context_const_i8_array {
    pub __storage: __packed_format_arg_store_format_context_1,
}

impl __format_arg_store_format_context_const_i8_array {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *const [i8; 1]) {
        (*this).__storage = __packed_format_arg_store_format_context_1::new();
        __create_packed_storage_format_context_const_i8_array(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
        );
    }
}
