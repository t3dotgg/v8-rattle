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
    __arg_t_, __basic_format_arg_value_format_context, __packed_arg_t_bits, basic_format_arg_format_context,
};
use crate::lib::__iterator::access::__Cr_begin_T_23_2e67b;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::lib::__format::format_arg_store::__create_format_arg_format_context_const_i8_ptr;

/// Pseudo constuctor for basic_format_arg
///
/// Modeled after template<class T> explicit basic_format_arg(T& v) noexcept;
/// [format.arg]/4-6
pub unsafe fn __create_format_arg_format_context_const_i8_array(
    __value: *const [i8; 1],
) -> basic_format_arg_format_context {
    let arg = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    let pbegin = __Cr_begin_T_23_2e67b::<i8, 1>(__value);
    let pzero = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(pbegin, 1, 0);
    rt::check!(!pzero.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"format_arg_store.h:204: libc++ Hardening assertion __pzero != nullptr failed: formatting a non-null-terminated array\n".as_ptr()));
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(basic_string_view::<i8, char_traits_i8>::new_T(
            pbegin,
            rt::ptr_diff(pzero, pbegin) as usize,
        )),
    )
}

pub unsafe fn __create_format_arg_format_context_string(__value: *mut string) -> basic_format_arg_format_context {
    let arg = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(basic_string_view::<i8, char_traits_i8>::new_T(
            string::__Cr_data_2ff9e(__value),
            string::__Cr_size_const_a6eef(__value),
        )),
    )
}

pub unsafe fn __create_format_arg_format_context_string_view(
    __value: basic_string_view<i8, char_traits_i8>,
) -> basic_format_arg_format_context {
    let arg = __arg_t_::__string_view;
    // Not all types can be used to directly initialize the
    // __basic_format_arg_value.  First handle all types needing adjustment, the
    // final else requires no adjustment.
    // Using std::size on a character array will add the NUL-terminator to the size.
    // When the _Traits or _Allocator are different an implicit conversion will fail.
    basic_format_arg_format_context::new___arg_t(
        arg,
        __basic_format_arg_value_format_context::new_string_view(basic_string_view::<i8, char_traits_i8>::new_T(
            __value.data(),
            __value.size(),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __create_packed_storage_Lambda<_Args0, _Args1, T> {
    pub __args: *mut T,
    pub __shift: *mut i32,
    pub __types: *mut usize,
    pub __values: *mut *mut __basic_format_arg_value_format_context,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

pub type __create_packed_storage_format_context_e0a1_Lambda = __create_packed_storage_Lambda<
    basic_string_view<i8, char_traits_i8>,
    basic_string_view<i8, char_traits_i8>,
    basic_string_view<i8, char_traits_i8>,
>;

pub type __format___create_packed_storage_format_context_5c4f_Lambda_223_fe5e2 = __create_packed_storage_Lambda<
    basic_string_view<i8, char_traits_i8>,
    string,
    basic_string_view<i8, char_traits_i8>,
>;

pub type __create_packed_storage_format_context_string_string_Lambda =
    __create_packed_storage_Lambda<string, string, string>;

pub type __format___create_packed_storage_format_context_5c4f_Lambda_223_c22e8 =
    __create_packed_storage_Lambda<basic_string_view<i8, char_traits_i8>, string, string>;

pub type __create_packed_storage_format_context_a35a_Lambda =
    __create_packed_storage_Lambda<*const i8, *const i8, *const i8>;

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
        *(*this).__shift = (*(*this).__shift).wrapping_add(__packed_arg_t_bits as i32);
        let v_1 = *(*this).__values;
        *(*this).__values = v_1.add(1);
        *v_1 = arg.__value_;
    }
}

impl __create_packed_storage_format_context_a35a_Lambda {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn __format_call_const_d7a6b(this: *const Self) {
        let arg = __create_format_arg_format_context_const_i8_ptr(*(*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type_ as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type_ as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(__packed_arg_t_bits as i32);
        let v_1 = *(*this).__values;
        *(*this).__values = v_1.add(1);
        *v_1 = arg.__value_;
    }
}

impl<_Args0: Copy> __create_packed_storage_Lambda<_Args0, string, string> {
    #[inline]
    pub unsafe fn __format_call_const_c2739(this: *const Self) {
        let arg = __create_format_arg_format_context_string((*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type_ as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type_ as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(__packed_arg_t_bits as i32);
        let v_1 = *(*this).__values;
        *(*this).__values = v_1.add(1);
        *v_1 = arg.__value_;
    }
}

impl<_Args1: Copy>
    __create_packed_storage_Lambda<basic_string_view<i8, char_traits_i8>, _Args1, basic_string_view<i8, char_traits_i8>>
{
    #[inline]
    pub unsafe fn __format_call_const_691d9(this: *const Self) {
        let arg = __create_format_arg_format_context_string_view(*(*this).__args);
        if *(*this).__shift != 0 {
            *(*this).__types |= (arg.__type_ as usize).wrapping_shl(*(*this).__shift as u32);
        } else {
            // Assigns the initial value.
            *(*this).__types = arg.__type_ as usize;
        }
        *(*this).__shift = (*(*this).__shift).wrapping_add(__packed_arg_t_bits as i32);
        let v_1 = *(*this).__values;
        *(*this).__values = v_1.add(1);
        *v_1 = arg.__value_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __packed_format_arg_store<const _Np: usize> {
    pub __values_: [__basic_format_arg_value_format_context; _Np],
    pub __types_: usize,
}

impl<const _Np: usize> __packed_format_arg_store<_Np> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __values_: {
                let mut v_1 = rt::room::<[__basic_format_arg_value_format_context; _Np]>();
                rt::construct_array(
                    &raw mut v_1 as *mut __basic_format_arg_value_format_context,
                    rt::len(&raw const v_1),
                    |e_2| *e_2 = __basic_format_arg_value_format_context::new(),
                );
                v_1
            },
            __types_: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store<_Args0, _Args1> {
    pub __storage: __packed_format_arg_store<2>,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __format_arg_store_format_context_const_i8_array {
    pub __storage: __packed_format_arg_store<1>,
}

pub type __format_arg_store_format_context_ed64 = __format_arg_store<basic_string_view<i8, char_traits_i8>, string>;

pub type __format_arg_store_format_context_de11 =
    __format_arg_store<basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

impl __format_arg_store_format_context_const_i8_array {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __args: *const [i8; 1]) {
        (*this).__storage = __packed_format_arg_store::<1>::new();
        __create_packed_storage_format_context_const_i8_array(
            &raw mut (*this).__storage.__types_,
            &raw mut (*this).__storage.__values_ as *mut __basic_format_arg_value_format_context,
            __args,
        );
    }
}
