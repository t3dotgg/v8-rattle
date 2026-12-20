// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_integral.h

use crate::lib::__charconv::to_chars_integral::{__hex_to_upper, to_chars_u128_0, to_chars_u32_0, to_chars_usize_0};
use crate::lib::__charconv::traits::{__complement, __complement_usize};
use crate::lib::__format::buffer::__output_buffer_i8;
use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_error::__throw_format_error;
use crate::lib::__format::formatter_output::{
    __copy_3594, __copy_ebff, __fill_i8_4a1f, __fill_i8_6e8a, __padding_size, __padding_size_result, __transform_949d,
    __write_296b, __write_const_i8_ptr_i8_b9ee, __write_e21b, __write_string_no_precision_i8_0db9,
    __write_transformed_ce29,
};
use crate::lib::__format::parser_std_format_spec::__parsed_specifications_i8;
use crate::lib::__format::parser_std_format_spec_data::{__alignment_, __sign, __sign_, __type_};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_eq_T_T_198_c4199, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_cf9af, __wrap_iter};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__locale_dir::num::numpunct_i8;
use crate::lib::__memory::pointer_traits::to_address;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::make_unsigned::{__to_unsigned_like, __to_unsigned_like_isize};
use crate::lib::__utility::unreachable::__libcpp_unreachable;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::test_::shared::copies::lib::__charconv::traits::__complement_u128;
use crate::test_::shared::copies::lib::__locale_dir::locale::use_facet_numpunct_i8;
use crate::test_::shared::copies::lib::__type_traits::make_unsigned::__to_unsigned_like_i128;

//
// Generic
//

#[inline]
pub unsafe fn __insert_sign_i8_ptr(mut __buf: *mut i8, __negative: bool, __sign: __sign) -> *mut i8 {
    if __negative {
        let v_1 = __buf;
        __buf = v_1.add(1);
        *v_1 = b'-' as i8;
    } else {
        match __sign {
            __sign_::__default | __sign_::__minus => {
                // No sign added.
            }
            __sign_::__plus => {
                let v_2 = __buf;
                __buf = v_2.add(1);
                *v_2 = b'+' as i8;
            }
            __sign_::__space => {
                let v_3 = __buf;
                __buf = v_3.add(1);
                *v_3 = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

#[inline]
pub unsafe fn __insert_sign___wrap_iter_i8_ptr(
    mut __buf: __wrap_iter<*mut i8>,
    __negative: bool,
    __sign: __sign,
) -> __wrap_iter<*mut i8> {
    if __negative {
        *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut __buf, 0).op_deref() = b'-' as i8;
    } else {
        match __sign {
            __sign_::__default | __sign_::__minus => {
                // No sign added.
            }
            __sign_::__plus => {
                *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut __buf, 0).op_deref() = b'+' as i8;
            }
            __sign_::__space => {
                *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut __buf, 0).op_deref() = b' ' as i8;
            }
            _ => {}
        }
    }
    __buf
}

/// *
/// Determines the required grouping based on the size of the input.
///
/// The grouping's last element will be repeated. For simplicity this repeating
/// is unwrapped based on the length of the input. (When the input is short some
/// groups are not processed.)
///
/// @returns The size of the groups to write. This means the number of
/// separator characters written is size() - 1.
///
/// @note Since zero-sized groups cause issues they are silently ignored.
///
/// @note The grouping field of the locale is always a @c std::string,
/// regardless whether the @c std::numpunct's type is @c char or @c wchar_t.
#[inline]
pub unsafe fn __determine_grouping(ret: *mut basic_string<i8>, mut __size: isize, __grouping: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _r = rt::guard(ret);
    let end = <basic_string<i8>>::__Cr_end_const_83253(__grouping).__Cr_op_sub_isize_const_2c247(1);
    let mut ptr = <basic_string<i8>>::__Cr_begin_const_a7072(__grouping);
    loop {
        __size = __size.wrapping_sub(*ptr.op_deref() as isize);
        if __size > 0 {
            <basic_string<i8>>::push_back(ret, *ptr.op_deref());
        } else {
            // __size <= 0 so the value pushed will be <= *__ptr.
            <basic_string<i8>>::push_back(ret, (*ptr.op_deref()).wrapping_add(__size as i8));
            core::mem::forget(_r);
            return;
        }
        // Proceed to the next group.
        if !__Cr_op_eq_T_T_1f82b::<i8>(ptr, end) {
            loop {
                __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut ptr);
                // Skip grouping with a width of 0.
                if !(*ptr.op_deref() == 0 && !__Cr_op_eq_T_T_1f82b::<i8>(ptr, end)) {
                    break;
                }
            }
        }
    }
}

//
// Char
//

pub unsafe fn __format_char_i8_i128_dbb0(
    __value: i128,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i128 || __value > i8::MAX as i128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_i8_d8cc(
    __value: i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    let c = __value;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_i32_8d47(
    __value: i32,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i32 || __value > i8::MAX as i32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_i64_0e89(
    __value: i64,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    if __value < i8::MIN as i64 || __value > i8::MAX as i64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_u128_7b56(
    __value: u128,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u128 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_u32_3e71(
    __value: u32,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u32 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

pub unsafe fn __format_char_i8_u64_17dd(
    __value: u64,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // cmp_less and cmp_greater can't be used for character types.
    // _CharT is signed _Tp is unsigned
    if __value > i8::MAX as u8 as u64 {
        __throw_format_error(c"Integral value outside the range of the char type".as_ptr());
    }
    let c = __value as i8;
    __write_const_i8_ptr_i8_b9ee(&raw const c, (&raw const c).add(1), __out_it, __specs)
}

//
// Integer
//

/// * Wrapper around @ref to_chars, returning the output iterator.
pub unsafe fn __to_buffer___wrap_iter_i8_ptr_u128(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: u128,
    __base: i32,
) -> __wrap_iter<*mut i8> {
    // TODO FMT Evaluate code overhead due to not calling the internal function
    // directly. (Should be zero overhead.)
    let r = to_chars_u128_0(to_address::<*mut i8>(__first), to_address::<*mut i8>(__last), __value, __base);
    let diff: isize = rt::ptr_diff(r.ptr, to_address::<*mut i8>(__first));
    __first.__Cr_op_add_isize_const_972f5(diff)
}

pub unsafe fn __to_buffer___wrap_iter_i8_ptr_u32(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: u32,
    __base: i32,
) -> __wrap_iter<*mut i8> {
    // TODO FMT Evaluate code overhead due to not calling the internal function
    // directly. (Should be zero overhead.)
    let r = to_chars_u32_0(to_address::<*mut i8>(__first), to_address::<*mut i8>(__last), __value, __base);
    let diff: isize = rt::ptr_diff(r.ptr, to_address::<*mut i8>(__first));
    __first.__Cr_op_add_isize_const_972f5(diff)
}

pub unsafe fn __to_buffer___wrap_iter_i8_ptr_usize(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: usize,
    __base: i32,
) -> __wrap_iter<*mut i8> {
    // TODO FMT Evaluate code overhead due to not calling the internal function
    // directly. (Should be zero overhead.)
    let r = to_chars_usize_0(to_address::<*mut i8>(__first), to_address::<*mut i8>(__last), __value, __base);
    let diff: isize = rt::ptr_diff(r.ptr, to_address::<*mut i8>(__first));
    __first.__Cr_op_add_isize_const_972f5(diff)
}

pub unsafe fn __write_using_decimal_separators_9cea(
    mut __out_it: back_insert_iterator<__output_buffer_i8>,
    __begin: __wrap_iter<*mut i8>,
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __grouping: *mut basic_string<i8>,
    __sep: i8,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // [sign][prefix]
    // data
    let size = (__Cr_op_sub_T_T_218_cf9af::<i8>(__first, __begin)
        .wrapping_add(__Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first)) as usize)
        .wrapping_add(<basic_string<i8>>::__Cr_size_const_a6eef(__grouping).wrapping_sub(1)) as i32; // number of separator characters
    let mut padding = __padding_size_result { __before_: 0, __after_: 0 };
    if __specs.__alignment_() == __alignment_::__zero_padding {
        // Write [sign][prefix].
        __out_it = __copy_ebff(__begin, __first, __out_it);
        if __specs.__width_ > size {
            // Write zero padding.
            padding.__before_ = __specs.__width_.wrapping_sub(size) as usize;
            __out_it = __fill_i8_6e8a(__out_it, __specs.__width_.wrapping_sub(size) as usize, b'0' as i8);
        }
    } else {
        if __specs.__width_ > size {
            // Determine padding and write padding.
            padding = __padding_size(size as usize, __specs.__width_ as usize, __specs.__alignment_());
            __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
        }
        // Write [sign][prefix].
        __out_it = __copy_ebff(__begin, __first, __out_it);
    }
    let mut r = <basic_string<i8>>::rbegin(__grouping);
    let e = <basic_string<i8>>::rend(__grouping).op_sub(1);
    // The output is divided in small groups of numbers to write:
    // - A group before the first separator.
    // - A separator and a group, repeated for the number of separators.
    // - A group after the last separator.
    // This loop achieves that process by testing the termination condition
    // midway in the loop.
    //
    // TODO FMT This loop evaluates the loop invariant `__parser.__type !=
    // _Flags::_Type::__hexadecimal_upper_case` for every iteration. (This test
    // happens in the __write call.) Benchmark whether making two loops and
    // hoisting the invariant is worth the effort.
    loop {
        if __specs.__std_.__type_ == __type_::__hexadecimal_upper_case {
            __last = __first.__Cr_op_add_isize_const_972f5(*r.__Cr_op_deref_const_390b9() as isize);
            __out_it = __transform_949d(__first, __last, __out_it, Some(__hex_to_upper));
            __first = __last;
        } else {
            __out_it = __copy_3594(__first, *r.__Cr_op_deref_const_390b9() as usize, __out_it);
            __wrap_iter::<*mut i8>::__Cr_op_add_assign_isize_e160d(
                &raw mut __first,
                *r.__Cr_op_deref_const_390b9() as isize,
            );
        }
        if __Cr_op_eq_T_T_198_c4199::<i8>(r, e) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut i8>>::__Cr_op_inc_993af(&raw mut r);
        back_insert_iterator::<__output_buffer_i8>::__Cr_op_assign_i8_ref_af69e(
            back_insert_iterator::<__output_buffer_i8>::op_deref(
                &mut back_insert_iterator::<__output_buffer_i8>::op_post_inc(&raw mut __out_it, 0),
            ),
            __sep,
        );
    }
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

pub unsafe fn __format_integer_u128_d597(
    __value: u128,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
    __negative: bool,
    __begin: __wrap_iter<*mut i8>,
    __end: __wrap_iter<*mut i8>,
    mut __prefix: *const i8,
    __base: i32,
) -> back_insert_iterator<__output_buffer_i8> {
    let mut first = __insert_sign___wrap_iter_i8_ptr(__begin, __negative, __specs.__std_.__sign_());
    if __specs.__std_.__alternate_form_() && !__prefix.is_null() {
        while *__prefix != 0 {
            *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut first, 0).op_deref() = *__prefix;
            __prefix = __prefix.add(1);
        }
    }
    let last = __to_buffer___wrap_iter_i8_ptr_u128(first, __end, __value, __base);
    if __specs.__std_.__locale_specific_form_() {
        let np: *const numpunct_i8 = {
            rt::temp!(t_1, locale);
            format_context::locale(t_1.p(), __ctx);
            use_facet_numpunct_i8(t_1.live())
        };
        let mut grouping = rt::room!(basic_string<i8>);
        numpunct_i8::grouping(&raw mut grouping, np);
        let _grouping = rt::guard(&raw mut grouping);
        let size = __Cr_op_sub_T_T_218_cf9af::<i8>(last, first);
        // Writing the grouped form has more overhead than the normal output
        // routines. If there will be no separators written the locale-specific
        // form is identical to the normal routine. Test whether to grouped form
        // is required.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const grouping)
            && size > *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut grouping, 0) as isize
        {
            return {
                rt::temp!(t_2, basic_string<i8>);
                __write_using_decimal_separators_9cea(
                    format_context::out(__ctx),
                    __begin,
                    first,
                    last,
                    {
                        __determine_grouping(t_2.p(), size, &raw const grouping);
                        t_2.live()
                    },
                    numpunct_i8::thousands_sep(np),
                    __specs,
                )
            };
        }
    }
    let mut out_it = format_context::out(__ctx);
    if __specs.__alignment_() != __alignment_::__zero_padding {
        first = __begin;
    } else {
        // __buf contains [sign][prefix]data
        //                              ^ location of __first
        // The zero padding is done like:
        // - Write [sign][prefix]
        // - Write data right aligned with '0' as fill character.
        out_it = __copy_ebff(__begin, first, out_it);
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
        let size_2 = __Cr_op_sub_T_T_218_cf9af::<i8>(first, __begin) as i32;
        __specs.__width_ = __specs.__width_.wrapping_sub(size_2.min(__specs.__width_));
    }
    if __specs.__std_.__type_ != __type_::__hexadecimal_upper_case {
        return __write_296b(first, last, format_context::out(__ctx), __specs);
    }
    __write_transformed_ce29(first, last, format_context::out(__ctx), __specs, Some(__hex_to_upper))
}

pub unsafe fn __format_integer_u32_cd05(
    __value: u32,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
    __negative: bool,
    __begin: __wrap_iter<*mut i8>,
    __end: __wrap_iter<*mut i8>,
    mut __prefix: *const i8,
    __base: i32,
) -> back_insert_iterator<__output_buffer_i8> {
    let mut first = __insert_sign___wrap_iter_i8_ptr(__begin, __negative, __specs.__std_.__sign_());
    if __specs.__std_.__alternate_form_() && !__prefix.is_null() {
        while *__prefix != 0 {
            *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut first, 0).op_deref() = *__prefix;
            __prefix = __prefix.add(1);
        }
    }
    let last = __to_buffer___wrap_iter_i8_ptr_u32(first, __end, __value, __base);
    if __specs.__std_.__locale_specific_form_() {
        let np: *const numpunct_i8 = {
            rt::temp!(t_1, locale);
            format_context::locale(t_1.p(), __ctx);
            use_facet_numpunct_i8(t_1.live())
        };
        let mut grouping = rt::room!(basic_string<i8>);
        numpunct_i8::grouping(&raw mut grouping, np);
        let _grouping = rt::guard(&raw mut grouping);
        let size = __Cr_op_sub_T_T_218_cf9af::<i8>(last, first);
        // Writing the grouped form has more overhead than the normal output
        // routines. If there will be no separators written the locale-specific
        // form is identical to the normal routine. Test whether to grouped form
        // is required.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const grouping)
            && size > *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut grouping, 0) as isize
        {
            return {
                rt::temp!(t_2, basic_string<i8>);
                __write_using_decimal_separators_9cea(
                    format_context::out(__ctx),
                    __begin,
                    first,
                    last,
                    {
                        __determine_grouping(t_2.p(), size, &raw const grouping);
                        t_2.live()
                    },
                    numpunct_i8::thousands_sep(np),
                    __specs,
                )
            };
        }
    }
    let mut out_it = format_context::out(__ctx);
    if __specs.__alignment_() != __alignment_::__zero_padding {
        first = __begin;
    } else {
        // __buf contains [sign][prefix]data
        //                              ^ location of __first
        // The zero padding is done like:
        // - Write [sign][prefix]
        // - Write data right aligned with '0' as fill character.
        out_it = __copy_ebff(__begin, first, out_it);
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
        let size_2 = __Cr_op_sub_T_T_218_cf9af::<i8>(first, __begin) as i32;
        __specs.__width_ = __specs.__width_.wrapping_sub(size_2.min(__specs.__width_));
    }
    if __specs.__std_.__type_ != __type_::__hexadecimal_upper_case {
        return __write_296b(first, last, format_context::out(__ctx), __specs);
    }
    __write_transformed_ce29(first, last, format_context::out(__ctx), __specs, Some(__hex_to_upper))
}

pub unsafe fn __format_integer_usize_dedc(
    __value: usize,
    __ctx: *mut format_context,
    mut __specs: __parsed_specifications_i8,
    __negative: bool,
    __begin: __wrap_iter<*mut i8>,
    __end: __wrap_iter<*mut i8>,
    mut __prefix: *const i8,
    __base: i32,
) -> back_insert_iterator<__output_buffer_i8> {
    let mut first = __insert_sign___wrap_iter_i8_ptr(__begin, __negative, __specs.__std_.__sign_());
    if __specs.__std_.__alternate_form_() && !__prefix.is_null() {
        while *__prefix != 0 {
            *__wrap_iter::<*mut i8>::__Cr_op_post_inc_i32_623ed(&raw mut first, 0).op_deref() = *__prefix;
            __prefix = __prefix.add(1);
        }
    }
    let last = __to_buffer___wrap_iter_i8_ptr_usize(first, __end, __value, __base);
    if __specs.__std_.__locale_specific_form_() {
        let np: *const numpunct_i8 = {
            rt::temp!(t_1, locale);
            format_context::locale(t_1.p(), __ctx);
            use_facet_numpunct_i8(t_1.live())
        };
        let mut grouping = rt::room!(basic_string<i8>);
        numpunct_i8::grouping(&raw mut grouping, np);
        let _grouping = rt::guard(&raw mut grouping);
        let size = __Cr_op_sub_T_T_218_cf9af::<i8>(last, first);
        // Writing the grouped form has more overhead than the normal output
        // routines. If there will be no separators written the locale-specific
        // form is identical to the normal routine. Test whether to grouped form
        // is required.
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const grouping)
            && size > *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut grouping, 0) as isize
        {
            return {
                rt::temp!(t_2, basic_string<i8>);
                __write_using_decimal_separators_9cea(
                    format_context::out(__ctx),
                    __begin,
                    first,
                    last,
                    {
                        __determine_grouping(t_2.p(), size, &raw const grouping);
                        t_2.live()
                    },
                    numpunct_i8::thousands_sep(np),
                    __specs,
                )
            };
        }
    }
    let mut out_it = format_context::out(__ctx);
    if __specs.__alignment_() != __alignment_::__zero_padding {
        first = __begin;
    } else {
        // __buf contains [sign][prefix]data
        //                              ^ location of __first
        // The zero padding is done like:
        // - Write [sign][prefix]
        // - Write data right aligned with '0' as fill character.
        out_it = __copy_ebff(__begin, first, out_it);
        __specs.set___alignment_(__alignment_::__right);
        __specs.__fill_.__data[0] = b'0' as i8;
        let size_2 = __Cr_op_sub_T_T_218_cf9af::<i8>(first, __begin) as i32;
        __specs.__width_ = __specs.__width_.wrapping_sub(size_2.min(__specs.__width_));
    }
    if __specs.__std_.__type_ != __type_::__hexadecimal_upper_case {
        return __write_296b(first, last, format_context::out(__ctx), __specs);
    }
    __write_transformed_ce29(first, last, format_context::out(__ctx), __specs, Some(__hex_to_upper))
}

pub unsafe fn __format_integer_u128_i8_format_context(
    __value: u128,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
    __negative: bool,
) -> back_insert_iterator<__output_buffer_i8> {
    match __specs.__std_.__type_ {
        __type_::__binary_lower_case => {
            rt::local!(array, __Cr_array_b7f31<i8, 131>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 131>::begin(array),
                __Cr_array_b7f31::<i8, 131>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::__binary_upper_case => {
            rt::local!(array_2, __Cr_array_b7f31<i8, 131>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 131>::begin(array_2),
                __Cr_array_b7f31::<i8, 131>::end(array_2),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::__octal => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array_3, __Cr_array_b7f31<i8, 45>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 45>::begin(array_3),
                __Cr_array_b7f31::<i8, 45>::end(array_3),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::__default | __type_::__decimal => {
            rt::local!(array_4, __Cr_array_b7f31<i8, 40>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 40>::begin(array_4),
                __Cr_array_b7f31::<i8, 40>::end(array_4),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::__hexadecimal_lower_case => {
            rt::local!(array_5, __Cr_array_b7f31<i8, 35>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 35>::begin(array_5),
                __Cr_array_b7f31::<i8, 35>::end(array_5),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::__hexadecimal_upper_case => {
            rt::local!(array_6, __Cr_array_b7f31<i8, 35>);
            __format_integer_u128_d597(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 35>::begin(array_6),
                __Cr_array_b7f31::<i8, 35>::end(array_6),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_u32_i8_format_context(
    __value: u32,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
    __negative: bool,
) -> back_insert_iterator<__output_buffer_i8> {
    match __specs.__std_.__type_ {
        __type_::__binary_lower_case => {
            rt::local!(array, __Cr_array_b7f31<i8, 35>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 35>::begin(array),
                __Cr_array_b7f31::<i8, 35>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::__binary_upper_case => {
            rt::local!(array_2, __Cr_array_b7f31<i8, 35>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 35>::begin(array_2),
                __Cr_array_b7f31::<i8, 35>::end(array_2),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::__octal => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array_3, __Cr_array_b7f31<i8, 13>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 13>::begin(array_3),
                __Cr_array_b7f31::<i8, 13>::end(array_3),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::__default | __type_::__decimal => {
            rt::local!(array_4, __Cr_array_b7f31<i8, 11>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 11>::begin(array_4),
                __Cr_array_b7f31::<i8, 11>::end(array_4),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::__hexadecimal_lower_case => {
            rt::local!(array_5, __Cr_array_b7f31<i8, 11>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 11>::begin(array_5),
                __Cr_array_b7f31::<i8, 11>::end(array_5),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::__hexadecimal_upper_case => {
            rt::local!(array_6, __Cr_array_b7f31<i8, 11>);
            __format_integer_u32_cd05(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 11>::begin(array_6),
                __Cr_array_b7f31::<i8, 11>::end(array_6),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_usize_i8_format_context(
    __value: usize,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
    __negative: bool,
) -> back_insert_iterator<__output_buffer_i8> {
    match __specs.__std_.__type_ {
        __type_::__binary_lower_case => {
            rt::local!(array, __Cr_array_b7f31<i8, 67>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 67>::begin(array),
                __Cr_array_b7f31::<i8, 67>::end(array),
                c"0b".as_ptr(),
                2,
            )
        }
        __type_::__binary_upper_case => {
            rt::local!(array_2, __Cr_array_b7f31<i8, 67>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 67>::begin(array_2),
                __Cr_array_b7f31::<i8, 67>::end(array_2),
                c"0B".as_ptr(),
                2,
            )
        }
        __type_::__octal => {
            // Octal is special; if __value == 0 there's no prefix.
            rt::local!(array_3, __Cr_array_b7f31<i8, 24>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 24>::begin(array_3),
                __Cr_array_b7f31::<i8, 24>::end(array_3),
                if __value != 0 { c"0".as_ptr() } else { std::ptr::null::<i8>() },
                8,
            )
        }
        __type_::__default | __type_::__decimal => {
            rt::local!(array_4, __Cr_array_b7f31<i8, 21>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 21>::begin(array_4),
                __Cr_array_b7f31::<i8, 21>::end(array_4),
                std::ptr::null::<i8>(),
                10,
            )
        }
        __type_::__hexadecimal_lower_case => {
            rt::local!(array_5, __Cr_array_b7f31<i8, 19>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 19>::begin(array_5),
                __Cr_array_b7f31::<i8, 19>::end(array_5),
                c"0x".as_ptr(),
                16,
            )
        }
        __type_::__hexadecimal_upper_case => {
            rt::local!(array_6, __Cr_array_b7f31<i8, 19>);
            __format_integer_usize_dedc(
                __value,
                __ctx,
                __specs,
                __negative,
                __Cr_array_b7f31::<i8, 19>::begin(array_6),
                __Cr_array_b7f31::<i8, 19>::end(array_6),
                c"0X".as_ptr(),
                16,
            )
        }
        _ => __libcpp_unreachable(),
    }
}

pub unsafe fn __format_integer_i128_i8_format_context(
    __value: i128,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like_i128(__value);
    let negative = __value < 0;
    if negative {
        r = __complement_u128(r);
    }
    __format_integer_u128_i8_format_context(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_i32_i8_format_context(
    __value: i32,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like(__value);
    let negative = __value < 0;
    if negative {
        r = __complement(r);
    }
    __format_integer_u32_i8_format_context(r, __ctx, __specs, negative)
}

pub unsafe fn __format_integer_isize_i8_format_context(
    __value: isize,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // Depending on the std-format-spec string the sign and the value
    // might not be outputted together:
    // - alternate form may insert a prefix string.
    // - zero-padding may insert additional '0' characters.
    // Therefore the value is processed as a positive unsigned value.
    // The function @ref __insert_sign will a '-' when the value was negative.
    let mut r = __to_unsigned_like_isize(__value);
    let negative = __value < 0;
    if negative {
        r = __complement_usize(r);
    }
    __format_integer_usize_i8_format_context(r, __ctx, __specs, negative)
}

pub static __bool_strings_i8___true: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"true".as_ptr(),
        __size_: 4,
        _of: std::marker::PhantomData,
    });

pub static __bool_strings_i8___false: rt::Const<basic_string_view<i8, char_traits_i8>> =
    rt::Const::new(basic_string_view::<i8, char_traits_i8> {
        __data_: c"false".as_ptr(),
        __size_: 5,
        _of: std::marker::PhantomData,
    });

pub unsafe fn __format_bool_i8_format_context(
    __value: bool,
    __ctx: *mut format_context,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    if __specs.__std_.__locale_specific_form_() {
        let np: *const numpunct_i8 = {
            rt::temp!(t_1, locale);
            format_context::locale(t_1.p(), __ctx);
            use_facet_numpunct_i8(t_1.live())
        };
        let mut str_ = rt::room!(basic_string<i8>);
        if __value {
            numpunct_i8::truename(&raw mut str_, np);
        } else {
            numpunct_i8::falsename(&raw mut str_, np);
        }
        let _str = rt::guard(&raw mut str_);
        return __write_string_no_precision_i8_0db9(
            <basic_string<i8>>::to_string_view(&raw const str_),
            format_context::out(__ctx),
            __specs,
        );
    }
    let str_2: basic_string_view<i8, char_traits_i8> =
        if __value { *__bool_strings_i8___true.p() } else { *__bool_strings_i8___false.p() };
    __write_e21b(str_2.begin(), str_2.end(), format_context::out(__ctx), __specs)
}
