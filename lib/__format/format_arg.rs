// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_arg.h

use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_functions::__handle_replacement_field_c8a5_Lambda;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::parser_std_format_spec::__substitute_arg_id_format_context_Lambda;
use crate::lib::__utility::unreachable::__libcpp_unreachable;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string_view::string_view;
use crate::test_::shared::copies::lib::__functional::invoke::{
    __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_7a018, __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_b2e24,
    __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_00198, __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_d244f,
    __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_323c9, __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_94c1c,
    __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_af465, __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_f913d,
    __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_3d5b8, __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_508c2,
    __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_92c37, __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_e2cc9,
    __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_c6d05, __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_ffd4e,
    __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_58a8c,
    __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_7f8c9, __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_e1f87,
    __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_fa3ba,
    __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_a2ba5,
    __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_f5870,
    __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_19503,
    __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_b9023,
    __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_92e6b,
    __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_ffc95,
    __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_4ee4d, __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_da147,
    __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_2a255, __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_94a6f,
    __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_d2a9c, __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_e942d,
    __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_78c05,
    __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_facc5,
};

// The type stored in @ref basic_format_arg.
//
// @note The 128-bit types are unconditionally in the list to avoid the values
// of the enums to depend on the availability of 128-bit integers.
//
// @note The value is stored as a 5-bit value in the __packed_arg_t_bits. This
// limits the maximum number of elements to 32.
// When modifying update the test
// test/libcxx/utilities/format/format.arguments/format.arg/arg_t.compile.pass.cpp
// It could be packed in 4-bits but that means a new type directly becomes an
// ABI break. The packed type is 64-bit so this reduces the maximum number of
// packed elements from 16 to 12.
//
// @note Some members of this enum are an extension. These extensions need
// special behaviour in visit_format_arg. There they need to be wrapped in a
// handle to satisfy the user observable behaviour. The internal function
// __visit_format_arg doesn't do this wrapping. So in the format functions
// this function is used to avoid unneeded overhead.
pub type __arg_t = u8;
pub mod __arg_t_ {
    pub const __none: u8 = 0;
    pub const __boolean: u8 = 1;
    pub const __char_type: u8 = 2;
    pub const __int: u8 = 3;
    pub const __long_long: u8 = 4;
    pub const __i128: u8 = 5;
    pub const __unsigned: u8 = 6;
    pub const __unsigned_long_long: u8 = 7;
    pub const __u128: u8 = 8;
    pub const __float: u8 = 9;
    pub const __double: u8 = 10;
    pub const __long_double: u8 = 11;
    pub const __const_char_type_ptr: u8 = 12;
    pub const __string_view: u8 = 13;
    pub const __ptr: u8 = 14;
    pub const __handle: u8 = 15;
}

pub const __packed_arg_t_bits: u32 = 5;

pub const __packed_arg_t_mask: u8 = 0x1f;

pub const __packed_types_storage_bits: u32 = 64;

pub const __packed_types_max: u32 = __packed_types_storage_bits / __packed_arg_t_bits;

#[inline]
pub unsafe fn __use_packed_format_arg_store(__size: usize) -> bool { __size <= __packed_types_max as usize }

#[inline]
pub unsafe fn __get_packed_type(mut __types: usize, __id: usize) -> __arg_t {
    if __id > 0 {
        __types = __types.wrapping_shr(__id.wrapping_mul(__packed_arg_t_bits as usize) as u32);
    }
    __types as __arg_t & __packed_arg_t_mask
}

// This function is not user observable, so it can directly use the non-standard
// types of the "variant". See __arg_t for more details.
pub unsafe fn __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_d59d1(
    __vis: *mut __handle_replacement_field_c8a5_Lambda,
    mut __arg: basic_format_arg_format_context,
) {
    match __arg.__type_ {
        __arg_t_::__none => {
            __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_f5870(__vis, *__arg.__value_.__monostate_());
            return;
        }
        __arg_t_::__boolean => {
            __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_b2e24(__vis, *__arg.__value_.__boolean_());
            return;
        }
        __arg_t_::__char_type => {
            __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_fa3ba(__vis, *__arg.__value_.__char_type_());
            return;
        }
        __arg_t_::__int => {
            __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_92c37(__vis, *__arg.__value_.__int_());
            return;
        }
        __arg_t_::__long_long => {
            __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_c6d05(__vis, *__arg.__value_.__long_long_());
            return;
        }
        __arg_t_::__i128 => {
            __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_3d5b8(__vis, __arg.__value_.__i128_);
            return;
        }
        __arg_t_::__unsigned => {
            __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_94a6f(__vis, *__arg.__value_.__unsigned_());
            return;
        }
        __arg_t_::__unsigned_long_long => {
            __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_d2a9c(__vis, *__arg.__value_.__unsigned_long_long_());
            return;
        }
        __arg_t_::__u128 => {
            __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_da147(__vis, *__arg.__value_.__u128_());
            return;
        }
        __arg_t_::__float => {
            __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_00198(__vis, *__arg.__value_.__float_());
            return;
        }
        __arg_t_::__double => {
            __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_94c1c(__vis, *__arg.__value_.__double_());
            return;
        }
        __arg_t_::__long_double => {
            __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_b9023(__vis, __arg.__value_.__long_double_());
            return;
        }
        __arg_t_::__const_char_type_ptr => {
            __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_58a8c(
                __vis,
                *__arg.__value_.__const_char_type_ptr_(),
            );
            return;
        }
        __arg_t_::__string_view => {
            __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_92e6b(
                __vis,
                *__arg.__value_.__string_view_(),
            );
            return;
        }
        __arg_t_::__ptr => {
            __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_facc5(__vis, *__arg.__value_.__ptr_());
            return;
        }
        __arg_t_::__handle => {
            __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_af465(
                __vis,
                basic_format_arg_format_context_handle::new(__arg.__value_.__handle_()),
            );
            return;
        }
        _ => {}
    }
    __libcpp_unreachable()
}

pub unsafe fn __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_064b5(
    __vis: *mut __substitute_arg_id_format_context_Lambda,
    mut __arg: basic_format_arg_format_context,
) -> u32 {
    match __arg.__type_ {
        __arg_t_::__none => {
            return __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_a2ba5(
                __vis,
                *__arg.__value_.__monostate_(),
            );
        }
        __arg_t_::__boolean => {
            return __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_7a018(__vis, *__arg.__value_.__boolean_());
        }
        __arg_t_::__char_type => {
            return __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_e1f87(__vis, *__arg.__value_.__char_type_());
        }
        __arg_t_::__int => {
            return __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_e2cc9(__vis, *__arg.__value_.__int_());
        }
        __arg_t_::__long_long => {
            return __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_ffd4e(__vis, *__arg.__value_.__long_long_());
        }
        __arg_t_::__i128 => {
            return __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_508c2(__vis, __arg.__value_.__i128_);
        }
        __arg_t_::__unsigned => {
            return __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_2a255(__vis, *__arg.__value_.__unsigned_());
        }
        __arg_t_::__unsigned_long_long => {
            return __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_e942d(
                __vis,
                *__arg.__value_.__unsigned_long_long_(),
            );
        }
        __arg_t_::__u128 => {
            return __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_4ee4d(__vis, *__arg.__value_.__u128_());
        }
        __arg_t_::__float => {
            return __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_d244f(__vis, *__arg.__value_.__float_());
        }
        __arg_t_::__double => {
            return __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_323c9(__vis, *__arg.__value_.__double_());
        }
        __arg_t_::__long_double => {
            return __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_19503(__vis, __arg.__value_.__long_double_());
        }
        __arg_t_::__const_char_type_ptr => {
            return __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_7f8c9(
                __vis,
                *__arg.__value_.__const_char_type_ptr_(),
            );
        }
        __arg_t_::__string_view => {
            return __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_ffc95(
                __vis,
                *__arg.__value_.__string_view_(),
            );
        }
        __arg_t_::__ptr => {
            return __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_78c05(__vis, *__arg.__value_.__ptr_());
        }
        __arg_t_::__handle => {
            return __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_f913d(
                __vis,
                basic_format_arg_format_context_handle::new(__arg.__value_.__handle_()),
            );
        }
        _ => {}
    }
    __libcpp_unreachable()
}

// Contains the values used in basic_format_arg.
//
// This is a separate type so it's possible to store the values and types in
// separate arrays.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value_format_context {
    pub __i128_: i128,
}

impl __basic_format_arg_value_format_context {
    #[inline(always)]
    pub unsafe fn __monostate_(&self) -> *mut monostate { &raw const *self as *mut monostate }

    #[inline(always)]
    pub unsafe fn __boolean_(&self) -> *mut bool { &raw const *self as *mut bool }

    #[inline(always)]
    pub unsafe fn __char_type_(&self) -> *mut i8 { &raw const *self as *mut i8 }

    #[inline(always)]
    pub unsafe fn __int_(&self) -> *mut i32 { &raw const *self as *mut i32 }

    #[inline(always)]
    pub unsafe fn __unsigned_(&self) -> *mut u32 { &raw const *self as *mut u32 }

    #[inline(always)]
    pub unsafe fn __long_long_(&self) -> *mut i64 { &raw const *self as *mut i64 }

    #[inline(always)]
    pub unsafe fn __unsigned_long_long_(&self) -> *mut u64 { &raw const *self as *mut u64 }

    #[inline(always)]
    pub unsafe fn __u128_(&self) -> *mut u128 { &raw const *self as *mut u128 }

    #[inline(always)]
    pub unsafe fn __float_(&self) -> *mut f32 { &raw const *self as *mut f32 }

    #[inline(always)]
    pub unsafe fn __double_(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn __long_double_(&self) -> *mut rt::f80 { &raw const *self as *mut rt::f80 }

    #[inline(always)]
    pub unsafe fn __const_char_type_ptr_(&self) -> *mut *const i8 { &raw const *self as *mut *const i8 }

    #[inline(always)]
    pub unsafe fn __string_view_(&self) -> *mut string_view { &raw const *self as *mut string_view }

    #[inline(always)]
    pub unsafe fn __ptr_(&self) -> *mut *const rt::c_void { &raw const *self as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn __handle_(&self) -> *mut __basic_format_arg_value_format_context___handle {
        &raw const *self as *mut __basic_format_arg_value_format_context___handle
    }
}

// Contains the implementation for basic_format_arg::handle.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __basic_format_arg_value_format_context___handle {
    pub __ptr_: *const rt::c_void,
    pub __format_: Option<unsafe fn(*mut format_parse_context, *mut format_context, *const rt::c_void)>,
}

impl __basic_format_arg_value_format_context {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i128_: 0 } }

    #[inline]
    pub unsafe fn new_string_view(__value: string_view) -> Self {
        let mut this = Self { __i128_: 0 };
        *this.__string_view_() = __value;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg_format_context {
    pub __value_: __basic_format_arg_value_format_context,
    pub __type_: __arg_t,
}

impl basic_format_arg_format_context {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __value_: __basic_format_arg_value_format_context::new(), __type_: __arg_t_::__none }
    }

    #[inline]
    pub unsafe fn new___arg_t(__type: __arg_t, __value: __basic_format_arg_value_format_context) -> Self {
        Self { __value_: __value, __type_: __type }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_arg_format_context_handle {
    pub __handle_: *mut __basic_format_arg_value_format_context___handle,
}

impl basic_format_arg_format_context_handle {
    #[inline]
    pub unsafe fn format(self, __parse_ctx: *mut format_parse_context, __ctx: *mut format_context) {
        rt::known((*self.__handle_).__format_)(__parse_ctx, __ctx, (*self.__handle_).__ptr_);
    }

    #[inline]
    pub unsafe fn new(__handle: *mut __basic_format_arg_value_format_context___handle) -> Self {
        Self { __handle_: __handle }
    }
}
