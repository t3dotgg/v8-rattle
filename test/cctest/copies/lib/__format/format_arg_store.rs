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

use crate::lib::__format::format_arg::{
    __arg_t, __arg_t_, __basic_format_arg_value_format_context, __packed_arg_t_bits, basic_format_arg_format_context,
};
use crate::lib::__format::format_arg_store::{
    __create_format_arg_format_context_string, __create_format_arg_format_context_string_view,
    __packed_format_arg_store_format_context_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

// Pseudo constuctor for basic_format_arg
//
// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
// [format.arg]/4-6
pub unsafe fn __create_format_arg_format_context_const_i8_ptr(__value: *const i8) -> basic_format_arg_format_context {
    let arg: __arg_t = __arg_t_::__const_char_type_ptr;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    basic_format_arg_format_context::new___arg_t(arg, __basic_format_arg_value_format_context::new_i8_ptr(__value))
}

pub unsafe fn __create_packed_storage_format_context_a35a(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut *const i8,
    __args_4: *mut *const i8,
) {
    let mut shift: i32 = 0;
    let t_1: __format___create_packed_storage_format_context_a35a_Lambda_223_568f9 =
        __format___create_packed_storage_format_context_a35a_Lambda_223_568f9 {
            __args,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        };
    __format___create_packed_storage_format_context_a35a_Lambda_223_568f9::call(&raw const t_1);
    __format___create_packed_storage_format_context_a35a_Lambda_223_2a6b7::call(
        &__format___create_packed_storage_format_context_a35a_Lambda_223_2a6b7 {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        },
    );
}

pub unsafe fn __create_packed_storage_format_context_string_string(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut string,
    __args_4: *mut string,
) {
    let mut shift: i32 = 0;
    let t_1: __format___create_packed_storage_format_context_string_string_Lambda_223_c8fe8 =
        __format___create_packed_storage_format_context_string_string_Lambda_223_c8fe8 {
            __args,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        };
    __format___create_packed_storage_format_context_string_string_Lambda_223_c8fe8::call(&raw const t_1);
    __format___create_packed_storage_format_context_string_string_Lambda_223_fb090::call(
        &__format___create_packed_storage_format_context_string_string_Lambda_223_fb090 {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        },
    );
}

pub unsafe fn __create_packed_storage_format_context_e0a1(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut string_view,
    __args_4: *mut string_view,
) {
    let mut shift: i32 = 0;
    let t_1: __format___create_packed_storage_format_context_e0a1_Lambda_223_cfe28 =
        __format___create_packed_storage_format_context_e0a1_Lambda_223_cfe28 {
            __args,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        };
    __format___create_packed_storage_format_context_e0a1_Lambda_223_cfe28::call(&raw const t_1);
    __format___create_packed_storage_format_context_e0a1_Lambda_223_cb028::call(
        &__format___create_packed_storage_format_context_e0a1_Lambda_223_cb028 {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
        },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_e0a1_Lambda_223_cfe28 {
    pub __args: *mut string_view,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_e0a1_Lambda_223_cb028 {
    pub __args: *mut string_view,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_string_string_Lambda_223_c8fe8 {
    pub __args: *mut string,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_string_string_Lambda_223_fb090 {
    pub __args: *mut string,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_a35a_Lambda_223_568f9 {
    pub __args: *mut *const i8,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format___create_packed_storage_format_context_a35a_Lambda_223_2a6b7 {
    pub __args: *mut *const i8,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
}

impl __format___create_packed_storage_format_context_a35a_Lambda_223_568f9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_format_context_const_i8_ptr(*(*this).__args);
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

impl __format___create_packed_storage_format_context_a35a_Lambda_223_2a6b7 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let arg = __create_format_arg_format_context_const_i8_ptr(*(*this).__args);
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

impl __format___create_packed_storage_format_context_string_string_Lambda_223_c8fe8 {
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

impl __format___create_packed_storage_format_context_string_string_Lambda_223_fb090 {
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

impl __format___create_packed_storage_format_context_e0a1_Lambda_223_cfe28 {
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

impl __format___create_packed_storage_format_context_e0a1_Lambda_223_cb028 {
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
pub struct __format_arg_store_format_context_f656 {
    pub __storage: __packed_format_arg_store_format_context_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store_format_context_string_string {
    pub __storage: __packed_format_arg_store_format_context_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store_format_context_de11 {
    pub __storage: __packed_format_arg_store_format_context_2,
}

impl __format_arg_store_format_context_f656 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *mut *const i8, __args_2: *mut *const i8) {
        (*this).__storage = __packed_format_arg_store_format_context_2::new();
        __create_packed_storage_format_context_a35a(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}

impl __format_arg_store_format_context_string_string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *mut string, __args_2: *mut string) {
        (*this).__storage = __packed_format_arg_store_format_context_2::new();
        __create_packed_storage_format_context_string_string(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}

impl __format_arg_store_format_context_de11 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *mut string_view, __args_2: *mut string_view) {
        (*this).__storage = __packed_format_arg_store_format_context_2::new();
        __create_packed_storage_format_context_e0a1(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}
