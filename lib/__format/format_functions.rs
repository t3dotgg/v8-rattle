// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/format_functions.h

use crate::lib::__chrono::statically_widen::__statically_widen_i8;
use crate::lib::__format::buffer::{__allocating_buffer_i8, __output_buffer_i8};
use crate::lib::__format::format_arg::{
    __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_d59d1,
    basic_format_arg_format_context_handle,
};
use crate::lib::__format::format_arg_store::__format_arg_store_format_context_const_i8_array;
use crate::lib::__format::format_args::basic_format_args_format_context;
use crate::lib::__format::format_context::{__format_context_create_63bd, format_context};
use crate::lib::__format::format_error::__throw_format_error;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::format_string::__parse_arg_id_044b;
use crate::lib::__format::formatter_bool::formatter_bool;
use crate::lib::__format::formatter_char::{__formatter_char_i8, formatter_i8};
use crate::lib::__format::formatter_floating_point::{
    __formatter_floating_point_i8, formatter_f32, formatter_f64, formatter_rtf80,
};
use crate::lib::__format::formatter_integer::{
    __formatter_integer_i8, formatter_i128, formatter_i32, formatter_i64, formatter_u128, formatter_u32, formatter_u64,
};
use crate::lib::__format::formatter_pointer::{__formatter_pointer_i8, formatter_const_void_ptr};
use crate::lib::__format::formatter_string::{__formatter_string_i8, formatter_const_i8_ptr, formatter_string_view};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_locale_0, __optional_move_base_string_0, __optional_storage_base_string,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub unsafe fn make_format_args_format_context_const_i8_array(
    __args: *const [i8; 1],
) -> __format_arg_store_format_context_const_i8_array {
    rt::local!(v_1, __format_arg_store_format_context_const_i8_array);
    __format_arg_store_format_context_const_i8_array::ctor(v_1, __args);
    *v_1
}

#[inline]
pub unsafe fn __handle_replacement_field_c8a5(
    mut __begin: __wrap_iter<*const i8>,
    __end: __wrap_iter<*const i8>,
    __parse_ctx: *mut format_parse_context,
    __ctx: *mut format_context,
) -> __wrap_iter<*const i8> {
    let r = __parse_arg_id_044b(__begin, __end, __parse_ctx);
    if __Cr_op_eq_T_T_1f82b::<i8>(r.__last, __end) {
        __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
    }
    let mut parse = *r.__last.op_deref() as u8 == b':';
    match *r.__last.op_deref() {
        58 => {
            // The arg-id has a format-specifier, advance the input to the format-spec.
            format_parse_context::advance_to(__parse_ctx, r.__last.__Cr_op_add_isize_const_3e81d(1));
        }
        125 => {
            // The arg-id has no format-specifier.
            format_parse_context::advance_to(__parse_ctx, r.__last);
        }
        _ => {
            __throw_format_error(c"The argument index should end with a ':' or a '}'".as_ptr());
        }
    }
    __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_d59d1(
        &mut __handle_replacement_field_c8a5_Lambda { __parse_ctx, __ctx, __parse: &raw mut parse },
        format_context::arg(__ctx, r.__value as usize),
    );
    __begin = format_parse_context::begin(__parse_ctx);
    if __Cr_op_eq_T_T_1f82b::<i8>(__begin, __end) || *__begin.op_deref() as u8 != b'}' {
        __throw_format_error(c"The replacement field misses a terminating '}'".as_ptr());
    }
    *__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __begin)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __handle_replacement_field_c8a5_Lambda {
    pub __parse_ctx: *mut format_parse_context,
    pub __ctx: *mut format_context,
    pub __parse: *mut bool,
}

impl __handle_replacement_field_c8a5_Lambda {
    #[inline]
    pub unsafe fn call_i128(this: *const Self, __arg: i128) {
        let mut formatter = formatter_i128::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_i128_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_bool(this: *const Self, __arg: bool) {
        let mut formatter = formatter_bool::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                formatter_bool::parse_format_parse_context(&raw mut formatter, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, __arg: i8) {
        let mut formatter = formatter_i8::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_char_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_const_i8_ptr(this: *const Self, __arg: *const i8) {
        let mut formatter = formatter_const_i8_ptr::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_const_void_ptr(this: *const Self, __arg: *const rt::c_void) {
        let mut formatter = formatter_const_void_ptr::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_pointer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, __arg: f64) {
        let mut formatter = formatter_f64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_f64_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_f32(this: *const Self, __arg: f32) {
        let mut formatter = formatter_f32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_f32_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) {
        let mut formatter = formatter_i32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_i32_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_rtf80(this: *const Self, __arg: rt::f80) {
        let mut formatter = formatter_rtf80::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_floating_point_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_rtf80_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) {
        let mut formatter = formatter_i64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_i64_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_handle(this: *const Self, __arg: basic_format_arg_format_context_handle) {
        __arg.format((*this).__parse_ctx, (*this).__ctx);
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, __arg: basic_string_view<i8, char_traits_i8>) {
        let mut formatter = formatter_string_view::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_string_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.format_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u128(this: *const Self, __arg: u128) {
        let mut formatter = formatter_u128::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_u128_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) {
        let mut formatter = formatter_u32::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_u32_format_context(__arg, (*this).__ctx));
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) {
        let mut formatter = formatter_u64::new();
        if *(*this).__parse {
            format_parse_context::advance_to(
                (*this).__parse_ctx,
                __formatter_integer_i8::parse_format_parse_context(&raw mut formatter.base, (*this).__parse_ctx),
            );
        }
        format_context::advance_to((*this).__ctx, formatter.base.format_u64_format_context(__arg, (*this).__ctx));
    }
}

#[inline]
pub unsafe fn __vformat_to_90be(
    __parse_ctx: *mut format_parse_context,
    __ctx: *mut format_context,
) -> back_insert_iterator<__output_buffer_i8> {
    let mut begin = format_parse_context::begin(__parse_ctx);
    let end = format_parse_context::end(__parse_ctx);
    let mut out_it = format_context::out(__ctx);
    while !__Cr_op_eq_T_T_1f82b::<i8>(begin, end) {
        match *begin.op_deref() {
            123 => {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut begin);
                if __Cr_op_eq_T_T_1f82b::<i8>(begin, end) {
                    __throw_format_error(c"The format string terminates at a '{'".as_ptr());
                }
                if *begin.op_deref() as u8 != b'{' {
                    format_context::advance_to(__ctx, out_it);
                    begin = __handle_replacement_field_c8a5(begin, end, __parse_ctx, __ctx);
                    out_it = format_context::out(__ctx);
                    // The output is written and __begin points to the next character. So
                    // start the next iteration.
                    continue;
                }
            }
            125 => {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut begin);
                if __Cr_op_eq_T_T_1f82b::<i8>(begin, end) || *begin.op_deref() as u8 != b'}' {
                    __throw_format_error(c"The format string contains an invalid escape sequence".as_ptr());
                }
            }
            _ => {}
        }
        // Copy the character to the output verbatim.
        let p_1 = __wrap_iter::<*const i8>::__Cr_op_post_inc_i32_051b7(&raw mut begin, 0).op_deref();
        back_insert_iterator::<__output_buffer_i8>::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator::<__output_buffer_i8>::op_deref(
                &mut back_insert_iterator::<__output_buffer_i8>::op_post_inc(&raw mut out_it, 0),
            ),
            *p_1,
        );
    }
    out_it
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string_i8_i8_array_ref {
    pub __str_: basic_string_view<i8, char_traits_i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_format_string<_Args0, _Args1> {
    pub __str_: basic_string_view<i8, char_traits_i8>,
    pub _of: std::marker::PhantomData<(_Args0, _Args1)>,
}

pub type basic_format_string_i8_string_view_ref_string =
    basic_format_string<*mut basic_string_view<i8, char_traits_i8>, string>;

pub type basic_format_string_i8_0841 =
    basic_format_string<*mut basic_string_view<i8, char_traits_i8>, *mut basic_string_view<i8, char_traits_i8>>;

impl basic_format_string_i8_i8_array_ref {
    #[inline]
    pub unsafe fn get(self) -> basic_string_view<i8, char_traits_i8> { self.__str_ }
}

impl<_Args0: Copy, _Args1: Copy> basic_format_string<_Args0, _Args1> {
    #[inline]
    pub unsafe fn get(self) -> basic_string_view<i8, char_traits_i8> { self.__str_ }
}

pub unsafe fn __vformat_to_6071(
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __fmt: basic_string_view<i8, char_traits_i8>,
    __args: basic_format_args_format_context,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::temp!(t_2, __Cr_optional_695cf<locale, __optional_move_base_locale_0>);
    rt::temp!(t_1, format_context);
    __vformat_to_90be(
        &mut format_parse_context::new(__fmt, basic_format_args_format_context::__size(&raw const __args)),
        {
            __format_context_create_63bd(t_1.p(), __out_it, __args, {
                *t_2.p() =
                    __Cr_optional_695cf::<locale, __optional_move_base_locale_0>::__Cr_new_nullopt_t_77985(nullopt);
                t_2.live()
            });
            t_1.live()
        },
    )
}

/// The function is _LIBCPP_ALWAYS_INLINE since the compiler is bad at inlining
/// https://reviews.llvm.org/D110499#inline-1180704
/// TODO FMT Evaluate whether we want to file a Clang bug report regarding this.
#[inline(always)]
pub unsafe fn vformat_to_91fe(
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __fmt: basic_string_view<i8, char_traits_i8>,
    __args: basic_format_args_format_context,
) -> back_insert_iterator<__output_buffer_i8> {
    __vformat_to_6071(__out_it, __fmt, __args)
}

// Try constant folding the format string instead of going through the whole formatting machinery. If there is no
// constant folding no extra code should be emitted (with optimizations enabled) and the function returns nullopt. When
// constant folding is successful, the formatting is performed and the resulting string is returned.

pub unsafe fn __try_constant_folding_i8(
    ret: *mut __Cr_optional_695cf<string, __optional_move_base_string_0>,
    __fmt: basic_string_view<i8, char_traits_i8>,
    __args: basic_format_args_format_context,
) {
    // Fold strings not containing '{' or '}' to just return the string
    // Make sure the compiler knows this call can be eliminated
    // Fold '{}' to the appropriate conversion function
    op_eq_i8_char_traits_i8_1(
        __fmt,
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(__statically_widen_i8(
            c"{}".as_ptr(),
            (const { &[123, 125, 0i32] }).as_ptr(),
        )),
    );
    *ret = __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_new_nullopt_t_77985(nullopt);
}

/// TODO FMT This needs to be a template or std::to_chars(floating-point) availability markup
/// fires too eagerly, see http://llvm.org/PR61563.
#[inline(always)]
pub unsafe fn vformat_void(
    ret: *mut string,
    __fmt: basic_string_view<i8, char_traits_i8>,
    __args: basic_format_args_format_context,
) {
    let mut result = rt::room!(__Cr_optional_695cf<string, __optional_move_base_string_0>);
    __try_constant_folding_i8(&raw mut result, __fmt, __args);
    let _result = rt::guard(&raw mut result);
    if __optional_storage_base_string::__Cr_has_value_const_c7ad7(&raw const result.base.base.base.base.base) {
        string::__Cr_ctor_string_ref_c350e(
            ret,
            __Cr_optional_695cf::<string, __optional_move_base_string_0>::__Cr_op_deref_a3bed(&raw mut result),
        );
        return;
    }
    rt::local!(buffer, __allocating_buffer_i8);
    __allocating_buffer_i8::ctor(buffer);
    let _buffer = rt::guard(buffer);
    vformat_to_91fe(__output_buffer_i8::__make_output_iterator(buffer as *mut __output_buffer_i8), __fmt, __args);
    string::ctor_string_view_0(ret, __allocating_buffer_i8::__view(buffer), rt::zeroed!(allocator<i8>));
}

#[inline(always)]
pub unsafe fn format_i8_array_ref(
    ret: *mut string,
    __fmt: basic_format_string_i8_i8_array_ref,
    __args: *const [i8; 1],
) {
    vformat_void(
        ret,
        __fmt.get(),
        basic_format_args_format_context::new_const_i8_array(&make_format_args_format_context_const_i8_array(__args)),
    );
}
