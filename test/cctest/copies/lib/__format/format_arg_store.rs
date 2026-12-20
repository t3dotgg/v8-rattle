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

use crate::lib::__format::format_arg::{__arg_t_, __basic_format_arg_value_format_context, basic_format_arg_format_context};
use crate::lib::__format::format_arg_store::{
    __create_packed_storage_Lambda, __create_packed_storage_format_context_e0a1_Lambda,
    __create_packed_storage_format_context_string_string_Lambda, __format_arg_store,
    __format_arg_store_format_context_de11, __format_arg_store_format_context_string_string, __packed_format_arg_store,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

/// Pseudo constuctor for basic_format_arg
///
/// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
/// [format.arg]/4-6
pub unsafe fn __create_format_arg_format_context_const_i8_ptr(__value: *const i8) -> basic_format_arg_format_context {
    let arg = __arg_t_::__const_char_type_ptr;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    basic_format_arg_format_context::new___arg_t(arg, __basic_format_arg_value_format_context::new_i8_ptr(__value))
}

pub unsafe fn __create_packed_storage_format_context_a35a(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut *const i8,
    __args_4: *mut *const i8,
) {
    let mut shift: i32 = 0;
    let t_1 = __create_packed_storage_Lambda::<*const i8, *const i8, *const i8> {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    };
    <__create_packed_storage_Lambda<*const i8, *const i8>>::__format_call_const_d7a6b(&raw const t_1);
    <__create_packed_storage_Lambda<*const i8, *const i8>>::__format_call_const_d7a6b(
        &__create_packed_storage_Lambda::<*const i8, *const i8, *const i8> {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn __create_packed_storage_format_context_string_string(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut basic_string<i8>,
    __args_4: *mut basic_string<i8>,
) {
    let mut shift: i32 = 0;
    let t_1 = __create_packed_storage_format_context_string_string_Lambda {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    };
    __create_packed_storage_format_context_string_string_Lambda::__format_call_const_c2739(&raw const t_1);
    __create_packed_storage_format_context_string_string_Lambda::__format_call_const_c2739(
        &__create_packed_storage_format_context_string_string_Lambda {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn __create_packed_storage_format_context_e0a1(
    __types: *mut usize,
    mut __values: *mut __basic_format_arg_value_format_context,
    __args: *mut basic_string_view<i8, char_traits_i8>,
    __args_4: *mut basic_string_view<i8, char_traits_i8>,
) {
    let mut shift: i32 = 0;
    let t_1 = __create_packed_storage_format_context_e0a1_Lambda {
        __args,
        __shift: &raw mut shift,
        __types,
        __values: &raw mut __values,
        _of: std::marker::PhantomData,
    };
    __create_packed_storage_format_context_e0a1_Lambda::__format_call_const_691d9(&raw const t_1);
    __create_packed_storage_format_context_e0a1_Lambda::__format_call_const_691d9(
        &__create_packed_storage_format_context_e0a1_Lambda {
            __args: __args_4,
            __shift: &raw mut shift,
            __types,
            __values: &raw mut __values,
            _of: std::marker::PhantomData,
        },
    );
}

impl __format_arg_store<*const i8, *const i8> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *mut *const i8, __args_2: *mut *const i8) {
        (*this).__storage = __packed_format_arg_store::<2>::new();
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
    pub unsafe fn ctor_string_ref(this: *mut Self, __args: *mut basic_string<i8>, __args_2: *mut basic_string<i8>) {
        (*this).__storage = __packed_format_arg_store::<2>::new();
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
    pub unsafe fn ctor_string_view_ref_string_view_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
        __args_2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        (*this).__storage = __packed_format_arg_store::<2>::new();
        __create_packed_storage_format_context_e0a1(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
            __args_2,
        );
    }
}
