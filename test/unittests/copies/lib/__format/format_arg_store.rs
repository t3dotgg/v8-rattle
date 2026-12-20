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

use crate::lib::__format::format_arg::{__basic_format_arg_value_format_context, __packed_arg_t_bits};
use crate::lib::__format::format_arg_store::{
    __create_format_arg_format_context_string, __create_format_arg_format_context_string_view,
    __packed_format_arg_store_format_context_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

pub unsafe fn __create_packed_storage_format_context_5c4f(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut string_view,
    __args_4: *mut string,
) {
    let mut shift: i32 = 0;
    let t_1: __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 =
        __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 {
            __args,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        };
    __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2::call(&raw const t_1);
    __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8::call(
        &__format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8 {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 {
    pub __args: *mut string_view,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8 {
    pub __args: *mut string,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

impl __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_format_context_string((*this).__args);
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

impl __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_format_context_string_view(*(*this).__args);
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
pub struct __format_arg_store_format_context_ed64 {
    pub __storage: __packed_format_arg_store_format_context_2,
}

impl __format_arg_store_format_context_ed64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *mut string_view, __args_2: *mut string) {
        (*this).__storage = __packed_format_arg_store_format_context_2::new();
        __create_packed_storage_format_context_5c4f(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}
