// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/formatter_output.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__format::buffer::__output_buffer_i8;
use crate::lib::__format::parser_std_format_spec::{
    __column_width_rounding_, __estimate_column_width_i8___wrap_iter_const_i8_ptr, __parsed_specifications_i8,
};
use crate::lib::__format::parser_std_format_spec_data::{__alignment, __alignment_, __code_point_i8};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_cmp_T_T_200_76589, __Cr_op_sub_T_T_218_cf9af, __Cr_op_sub_T_T_218_d2053,
    __wrap_iter,
};
use crate::lib::__memory::pointer_traits::to_address;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::unreachable::__libcpp_unreachable;
use crate::lib::string_view::basic_string_view;
use crate::test_::shared::copies::lib::__bit::countl::countl_one_u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding_size_result {
    pub __before_: usize,
    pub __after_: usize,
}

#[inline]
pub unsafe fn __padding_size(__size: usize, __width: usize, __align: __alignment) -> __padding_size_result {
    let fill = __width.wrapping_sub(__size);
    match __align {
        __alignment_::__zero_padding => {
            __libcpp_unreachable();
        }
        __alignment_::__left => return __padding_size_result { __before_: 0, __after_: fill },
        __alignment_::__center => {
            // The extra padding is divided per [format.string.std]/3
            // __before = floor(__fill, 2);
            // __after = ceil(__fill, 2);
            let before = fill / 2;
            let after = fill.wrapping_sub(before);
            return __padding_size_result { __before_: before, __after_: after };
        }
        __alignment_::__default | __alignment_::__right => {
            return __padding_size_result { __before_: fill, __after_: 0 };
        }
        _ => {}
    }
    __libcpp_unreachable()
}

/// Copy wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __copy_i8_i8_e29f(
    __str: basic_string_view<i8, char_traits_i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __output_buffer_i8::__copy_i8(__out_it.__get_container(), __str);
    __out_it
}

pub unsafe fn __copy_i8_ptr_i8_i8_fb84(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __copy_i8_i8_e29f(basic_string_view::<i8, char_traits_i8>::new_i8_ptr_i8_ptr_340(__first, __last), __out_it)
}

pub unsafe fn __copy_const_i8_ptr_i8_7c9b(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __copy_i8_i8_e29f(basic_string_view::<i8, char_traits_i8>::new_const_i8_ptr_const_i8_ptr(__first, __last), __out_it)
}

pub unsafe fn __copy_ebff(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __copy_i8_i8_e29f(basic_string_view::<i8, char_traits_i8>::new_fa84(__first, __last), __out_it)
}

pub unsafe fn __copy_i8_ptr_i8_i8_51d3(
    __first: *mut i8,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __copy_i8_i8_e29f(basic_string_view::<i8, char_traits_i8>::new_T(__first, __n), __out_it)
}

pub unsafe fn __copy_3594(
    __first: __wrap_iter<*mut i8>,
    __n: usize,
    __out_it: back_insert_iterator<__output_buffer_i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __copy_i8_i8_e29f(basic_string_view::<i8, char_traits_i8>::new_T(to_address::<*mut i8>(__first), __n), __out_it)
}

/// Transform wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __transform_949d(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __operation: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    __output_buffer_i8::__transform___wrap_iter_i8_ptr_fn_i8(__out_it.__get_container(), __first, __last, __operation);
    __out_it
}

/// Fill wrapper.
///
/// This uses a "mass output function" of __format::__output_buffer when possible.
pub unsafe fn __fill_i8_6e8a(
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __n: usize,
    __value: i8,
) -> back_insert_iterator<__output_buffer_i8> {
    __output_buffer_i8::__fill(__out_it.__get_container(), __n, __value);
    __out_it
}

pub unsafe fn __fill_i8_4a1f(
    mut __out_it: back_insert_iterator<__output_buffer_i8>,
    __n: usize,
    mut __value: __code_point_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    let bytes = countl_one_u8(__value.__data[0] as u8) as usize;
    if bytes == 0 {
        return __fill_i8_6e8a(__out_it, __n, __value.__data[0]);
    }
    for _ in 0..__n {
        __out_it =
            __copy_i8_ptr_i8_i8_fb84(&raw mut __value.__data[0], (&raw mut __value.__data[0]).add(bytes), __out_it);
    }
    __out_it
}

/// Writes the input to the output with the required padding.
///
/// Since the output column width is specified the function can be used for
/// ASCII and Unicode output.
///
/// \pre \a __size <= \a __width. Using this function when this pre-condition
///      doesn't hold incurs an unwanted overhead.
///
/// \param __str       The string to write.
/// \param __out_it    The output iterator to write to.
/// \param __specs     The parsed formatting specifications.
/// \param __size      The (estimated) output column width. When the elements
///                    to be written are ASCII the following condition holds
///                    \a __size == \a __last - \a __first.
///
/// \returns           An iterator pointing beyond the last element written.
///
/// \note The type of the elements in range [\a __first, \a __last) can differ
/// from the type of \a __specs. Integer output uses \c std::to_chars for its
/// conversion, which means the [\a __first, \a __last) always contains elements
/// of the type \c char.
pub unsafe fn __write_i8_i8_bcd0(
    __str: basic_string_view<i8, char_traits_i8>,
    mut __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __size: isize,
) -> back_insert_iterator<__output_buffer_i8> {
    if __size >= __specs.__width_ as isize {
        return __copy_i8_i8_e29f(__str, __out_it);
    }
    let padding = __padding_size(__size as usize, __specs.__width_ as usize, __specs.__std_.__alignment_());
    __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
    __out_it = __copy_i8_i8_e29f(__str, __out_it);
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

pub unsafe fn __write_i8_ptr_i8_a284(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __size: isize,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_i8_i8_bcd0(
        basic_string_view::<i8, char_traits_i8>::new_i8_ptr_i8_ptr_340(__first, __last),
        __out_it,
        __specs,
        __size,
    )
}

pub unsafe fn __write_const_i8_ptr_i8_7d37(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __size: isize,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_i8_i8_bcd0(
        basic_string_view::<i8, char_traits_i8>::new_const_i8_ptr_const_i8_ptr(__first, __last),
        __out_it,
        __specs,
        __size,
    )
}

pub unsafe fn __write_3d19(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __size: isize,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            __Cr_op_cmp_T_T_200_76589::<i8>(__first, __last),
            _CmpUnspecifiedParam { _empty: 0 }
        ),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_i8_i8_bcd0(basic_string_view::<i8, char_traits_i8>::new_fa84(__first, __last), __out_it, __specs, __size)
}

pub unsafe fn __write_cec5(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __size: isize,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            __Cr_op_cmp_T_T_200_6820b::<i8>(__first, __last),
            _CmpUnspecifiedParam { _empty: 0 }
        ),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:233: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_i8_i8_bcd0(basic_string_view::<i8, char_traits_i8>::new_e39a(__first, __last), __out_it, __specs, __size)
}

/// \overload
///
/// Calls the function above where \a __size = \a __last - \a __first.
pub unsafe fn __write_i8_ptr_i8_3f3f(
    __first: *mut i8,
    __last: *mut i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_i8_ptr_i8_a284(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_const_i8_ptr_i8_b9ee(
    __first: *const i8,
    __last: *const i8,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __first <= __last,
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_const_i8_ptr_i8_7d37(__first, __last, __out_it, __specs, rt::ptr_diff(__last, __first))
}

pub unsafe fn __write_296b(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            __Cr_op_cmp_T_T_200_76589::<i8>(__first, __last),
            _CmpUnspecifiedParam { _empty: 0 }
        ),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_3d19(__first, __last, __out_it, __specs, __Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first))
}

pub unsafe fn __write_e21b(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            __Cr_op_cmp_T_T_200_6820b::<i8>(__first, __last),
            _CmpUnspecifiedParam { _empty: 0 }
        ),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:246: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    __write_cec5(__first, __last, __out_it, __specs, __Cr_op_sub_T_T_218_d2053::<i8>(__last, __first))
}

pub unsafe fn __write_transformed_ce29(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> back_insert_iterator<__output_buffer_i8> {
    rt::check!(
        __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(
            __Cr_op_cmp_T_T_200_76589::<i8>(__first, __last),
            _CmpUnspecifiedParam { _empty: 0 }
        ),
        __libcpp_verbose_abort_87ddb(
            c"%s".as_ptr(),
            c"formatter_output.h:260: libc++ Hardening assertion __first <= __last failed: Not a valid range\n"
                .as_ptr()
        )
    );
    let size = __Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first);
    if size >= __specs.__width_ as isize {
        return __transform_949d(__first, __last, __out_it, __op);
    }
    let padding = __padding_size(size as usize, __specs.__width_ as usize, __specs.__alignment_());
    __out_it = __fill_i8_4a1f(__out_it, padding.__before_, __specs.__fill_);
    __out_it = __transform_949d(__first, __last, __out_it, __op);
    __fill_i8_4a1f(__out_it, padding.__after_, __specs.__fill_)
}

/// Writes a string using format's width estimation algorithm.
///
/// \pre !__specs.__has_precision()
///
/// \note When \c _LIBCPP_HAS_UNICODE is false the function assumes the input is ASCII.
pub unsafe fn __write_string_no_precision_i8_0db9(
    __str: basic_string_view<i8, char_traits_i8>,
    __out_it: back_insert_iterator<__output_buffer_i8>,
    __specs: __parsed_specifications_i8,
) -> back_insert_iterator<__output_buffer_i8> {
    // No padding -> copy the string
    if !__specs.__has_width() {
        return __copy_i8_i8_e29f(__str, __out_it);
    }
    // Note when the estimated width is larger than size there's no padding. So
    // there's no reason to get the real size when the estimate is larger than or
    // equal to the minimum field width.
    let size = __estimate_column_width_i8___wrap_iter_const_i8_ptr(
        __str,
        __specs.__width_ as usize,
        __column_width_rounding_::__up,
    )
    .__width_;
    __write_i8_i8_bcd0(__str, __out_it, __specs, size as isize)
}

pub unsafe fn __truncate_i8(__str: *mut basic_string_view<i8, char_traits_i8>, __precision: i32) -> i32 {
    let result = __estimate_column_width_i8___wrap_iter_const_i8_ptr(
        *__str,
        __precision as usize,
        __column_width_rounding_::__down,
    );
    *__str = basic_string_view::<i8, char_traits_i8>::new_e39a((*__str).begin(), result.__last_);
    result.__width_ as i32
}
