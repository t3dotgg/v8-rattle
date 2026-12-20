// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/parser_std_format_spec.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__format::format_arg::{
    __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_064b5,
    basic_format_arg_format_context, basic_format_arg_format_context_handle,
};
use crate::lib::__format::format_context::format_context;
use crate::lib::__format::format_error::__throw_format_error;
use crate::lib::__format::format_parse_context::format_parse_context;
use crate::lib::__format::format_string::{
    __number_max, __parse_arg_id_044b, __parse_number___wrap_iter_const_i8_ptr,
    __parse_number_result___wrap_iter_const_i8_ptr,
};
use crate::lib::__format::parser_std_format_spec_data::{
    __alignment, __alignment_, __code_point_i8, __parser_data_i8, __sign, __sign_, __type, __type_,
};
use crate::lib::__format::unicode::{__code_point_view_i8, __consume_result, __extended_grapheme_cluster_view_i8};
use crate::lib::__format::width_estimation_table::__estimated_width;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string};
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::wrap_iter::{op_cmp_const_i8_ptr, op_sub_const_i8_ptr};
use crate::test_::shared::copies::lib::__algorithm::copy_n::copy_n_7aba;

#[inline]
pub unsafe fn __throw_invalid_option_format_error(__id: *const i8, __option: *const i8) -> ! {
    rt::temp!(t_5, string);
    rt::temp!(t_4, string);
    rt::temp!(t_3, string);
    rt::temp!(t_2, string);
    rt::temp!(t_1, string);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
        t_1.p(),
        {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_2.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    string::ctor_0(
                                        t_5.p(),
                                        c"The format specifier for ".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_5.live()
                                },
                                __id,
                            );
                            t_4.live()
                        },
                        c" does not allow the ".as_ptr(),
                    );
                    t_3.live()
                },
                __option,
            );
            t_2.live()
        },
        c" option".as_ptr(),
    );
    __throw_format_error(string::c_str(t_1.live()))
}

#[inline]
pub unsafe fn __throw_invalid_type_format_error(__id: *const i8) -> ! {
    rt::temp!(t_3, string);
    rt::temp!(t_2, string);
    rt::temp!(t_1, string);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
        t_1.p(),
        {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_2.p(),
                {
                    string::ctor_0(
                        t_3.p(),
                        c"The type option contains an invalid value for ".as_ptr(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_3.live()
                },
                __id,
            );
            t_2.live()
        },
        c" formatting argument".as_ptr(),
    );
    __throw_format_error(string::c_str(t_1.live()))
}

#[inline]
pub unsafe fn __parse_arg_id_6673(
    __begin: __wrap_iter_const_i8_ptr,
    __end: __wrap_iter_const_i8_ptr,
    __ctx: *mut format_parse_context,
) -> __parse_number_result___wrap_iter_const_i8_ptr {
    // This function is a wrapper to call the real parser. But it does the
    // validation for the pre-conditions and post-conditions.
    if op_eq___wrap_iter_const_i8_ptr_ref(__begin, __end) {
        __throw_format_error(c"End of input while parsing an argument index".as_ptr());
    }
    let mut r = __parse_arg_id_044b(__begin, __end, __ctx);
    if op_eq___wrap_iter_const_i8_ptr_ref(r.__last, __end) || *r.__last.__Cr_op_deref_const_ec9da() as u8 != b'}' {
        __throw_format_error(c"The argument index is invalid".as_ptr());
    }
    __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut r.__last);
    r
}

#[inline]
pub unsafe fn __substitute_arg_id_format_context(__format_arg: basic_format_arg_format_context) -> u32 {
    // [format.string.std]/8
    //   If the corresponding formatting argument is not of integral type...
    // This wording allows char and bool too. LWG-3720 changes the wording to
    //    If the corresponding formatting argument is not of standard signed or
    //    unsigned integer type,
    // This means the 128-bit will not be valid anymore.
    // TODO FMT Verify this resolution is accepted and add a test to verify
    //          128-bit integrals fail and switch to visit_format_arg.
    __Cr___visit_format_arg_Lambda_format_context_Lambda_ref_basic_format_arg_format_context_104_064b5(
        &mut __substitute_arg_id_format_context_Lambda { _empty: 0 },
        __format_arg,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __substitute_arg_id_format_context_Lambda {
    pub _empty: u8,
}

impl __substitute_arg_id_format_context_Lambda {
    #[inline]
    pub unsafe fn call_i128(this: *const Self, __arg: i128) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_bool(this: *const Self, __arg: bool) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_i8(this: *const Self, __arg: i8) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_const_i8_ptr(this: *const Self, __arg: *const i8) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_const_void_ptr(this: *const Self, __arg: *const rt::c_void) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, __arg: f64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_f32(this: *const Self, __arg: f32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_i32(this: *const Self, __arg: i32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg as u32 > __number_max {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_rtf80(this: *const Self, __arg: rt::f80) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_i64(this: *const Self, __arg: i64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        if __arg < 0 {
            __throw_format_error(c"An argument index may not have a negative value".as_ptr());
        }
        if __arg > __number_max as i64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }

    #[inline]
    pub unsafe fn call_handle(this: *const Self, __arg: basic_format_arg_format_context_handle) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_monostate(this: *const Self, __arg: monostate) -> u32 {
        __throw_format_error(c"The argument index value is too large for the number of arguments supplied".as_ptr())
    }

    #[inline]
    pub unsafe fn call_string_view(this: *const Self, __arg: string_view) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_u128(this: *const Self, __arg: u128) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        __throw_format_error(c"Replacement argument isn't a standard signed or unsigned integer type".as_ptr())
    }

    #[inline]
    pub unsafe fn call_u32(this: *const Self, __arg: u32) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        if __arg > __number_max {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg
    }

    #[inline]
    pub unsafe fn call_u64(this: *const Self, __arg: u64) -> u32 {
        // [format.string.std]/8
        // If { arg-idopt } is used in a width or precision, the value of the
        // corresponding formatting argument is used in its place. If the
        // corresponding formatting argument is not of standard signed or unsigned
        // integer type, or its value is negative for precision or non-positive for
        // width, an exception of type format_error is thrown.
        //
        // When an integral is used in a format function, it is stored as one of
        // the types checked below. Other integral types are promoted. For example,
        // a signed char is stored as an int.
        if __arg > __number_max as u64 {
            __throw_format_error(c"The value of the argument index exceeds its maximum value".as_ptr());
        }
        __arg as u32
    }
}

// These fields are a filter for which elements to parse.
//
// They default to false so when a new field is added it needs to be opted in
// explicitly.
#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct __fields {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __fields {
    #[inline(always)]
    pub unsafe fn __sign_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___sign_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 1, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___alternate_form_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __zero_padding_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 2, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___zero_padding_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 3, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___precision_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 4, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form_(&mut self, value: u16) {
        rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __type_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 5, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___type_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    // Determines the valid values for fill.
    //
    // Originally the fill could be any character except { and }. Range-based
    // formatters use the colon to mark the beginning of the
    // underlying-format-spec. To avoid parsing ambiguities these formatter
    // specializations prohibit the use of the colon as a fill character.
    #[inline(always)]
    pub unsafe fn __use_range_fill_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 6, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___use_range_fill_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __clear_brackets_(&self) -> u16 { rt::bits_get(&raw const self.bits_0, 7, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __consume_all_(&self) -> u16 { rt::bits_get(&raw const self.bits_1, 0, 1) as u16 }

    #[inline(always)]
    pub unsafe fn set___consume_all_(&mut self, value: u16) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }
}

// By not placing this constant in the formatter class it's not duplicated for
// char and wchar_t.
pub const __fields_bool: __fields = __fields { bits_0: 48, bits_1: 1 };

pub const __fields_integral: __fields = __fields { bits_0: 55, bits_1: 1 };

pub const __fields_floating_point: __fields = __fields { bits_0: 63, bits_1: 1 };

pub const __fields_string: __fields = __fields { bits_0: 40, bits_1: 1 };

pub const __fields_pointer: __fields = __fields { bits_0: 36, bits_1: 1 };

#[inline]
pub unsafe fn __create_type_mask(__t: __type) -> u32 {
    let shift = __t as u32;
    if shift == 0 {
        return 1;
    }
    if shift > 31 {
        __throw_format_error(c"The type does not fit in the mask".as_ptr());
    }
    1i32.wrapping_shl(shift) as u32
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __std {
    pub bits: u8,
    pub __type_: __type,
}

impl __std {
    #[inline(always)]
    pub unsafe fn __alignment_(&self) -> __alignment { rt::bits_get(&raw const self.bits, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment_(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __sign_(&self) -> __sign { rt::bits_get(&raw const self.bits, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign_(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form_(&self) -> bool { rt::bits_get(&raw const self.bits, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __locale_specific_form_(&self) -> bool { rt::bits_get(&raw const self.bits, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 6, 1, value as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __chrono {
    pub bits_0: u8,
    pub bits_1: u8,
}

impl __chrono {
    #[inline(always)]
    pub unsafe fn __alignment_(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment_(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __locale_specific_form_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __hour_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year_(&self) -> bool { rt::bits_get(&raw const self.bits_1, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name_(&self) -> bool { rt::bits_get(&raw const self.bits_1, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_1, 1, 1, value as u8) }
}

// Contains the parsed formatting specifications.
//
// This contains information for both the std-format-spec and the
// chrono-format-spec. This results in some unused members for both
// specifications. However these unused members don't increase the size
// of the structure.
//
// This struct doesn't cross ABI boundaries so its layout doesn't need to be
// kept stable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parsed_specifications_i8 {
    pub __std_: __std,
    // The requested width.
    //
    // When the format-spec used an arg-id for this field it has already been
    // replaced with the value of that arg-id.
    pub __width_: i32,
    // The requested precision.
    //
    // When the format-spec used an arg-id for this field it has already been
    // replaced with the value of that arg-id.
    pub __precision_: i32,
    pub __fill_: __code_point_i8,
}

impl __parsed_specifications_i8 {
    // The field __alignment_ is the first element in __std_ and __chrono_.
    // This allows the code to always inspect this value regards which member
    // of the union is the active member [class.union.general]/2.
    //
    // This is needed since the generic output routines handle the alignment of
    // the output.
    #[inline(always)]
    pub unsafe fn __alignment_(&self) -> __alignment {
        rt::bits_get_wide((&raw const *self).cast(), 0, 3) as __alignment
    }

    #[inline(always)]
    pub unsafe fn set___alignment_(&mut self, value: __alignment) {
        rt::bits_set_wide((&raw mut *self).cast(), 0, 3, value as u64)
    }

    #[inline(always)]
    pub unsafe fn __chrono_(&self) -> *mut __chrono { &raw const *self as *mut __chrono }
}

impl __parsed_specifications_i8 {
    #[inline]
    pub unsafe fn __has_width(self) -> bool { self.__width_ > 0 }

    #[inline]
    pub unsafe fn __has_precision(self) -> bool { self.__precision_ >= 0 }
}

// The parser for the std-format-spec.
//
// Note this class is a member of std::formatter specializations. It's
// expected developers will create their own formatter specializations that
// inherit from the std::formatter specializations. This means this class
// must be ABI stable. To aid the stability the unused bits in the class are
// set to zero. That way they can be repurposed if a future revision of the
// Standards adds new fields to std-format-spec.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser_i8 {
    pub base: __parser_data_i8,
}

impl __parser_i8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __parser_data_i8::new() } }

    #[inline]
    pub unsafe fn new___parser_data_i8(__data: __parser_data_i8) -> Self { Self { base: __data } }

    // Parses the format specification.
    //
    // Depending on whether the parsing is done compile-time or run-time
    // the method slightly differs.
    // - Only parses a field when it is in the __fields. Accepting all
    //   fields and then validating the valid ones has a performance impact.
    //   This is faster but gives slighly worse error messages.
    // - At compile-time when a field is not accepted the parser will still
    //   parse it and give an error when it's present. This gives a more
    //   accurate error.
    // The idea is that most times the format instead of the vformat
    // functions are used. In that case the error will be detected during
    // compilation and there is no need to pay for the run-time overhead.
    #[inline]
    pub unsafe fn __parse_format_parse_context(
        this: *mut Self,
        __ctx: *mut format_parse_context,
        __fields: __fields,
    ) -> __wrap_iter_const_i8_ptr {
        let mut begin = format_parse_context::begin(__ctx);
        let end = format_parse_context::end(__ctx);
        if op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            || *begin.__Cr_op_deref_const_ec9da() as u8 == b'}'
            || (__fields.__use_range_fill_() != 0 && *begin.__Cr_op_deref_const_ec9da() as u8 == b':')
        {
            return begin;
        }
        if Self::__parse_fill_align___wrap_iter_const_i8_ptr(this, &raw mut begin, end)
            && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
        {
            return begin;
        }
        if __fields.__sign_() != 0 {
            if Self::__parse_sign___wrap_iter_const_i8_ptr(this, &raw mut begin)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if __fields.__alternate_form_() != 0 {
            if Self::__parse_alternate_form___wrap_iter_const_i8_ptr(this, &raw mut begin)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if __fields.__zero_padding_() != 0 {
            if Self::__parse_zero_padding___wrap_iter_const_i8_ptr(this, &raw mut begin)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if Self::__parse_width_73a5(this, &raw mut begin, end, __ctx) && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
        {
            return begin;
        }
        if __fields.__precision_() != 0 {
            if Self::__parse_precision_992e(this, &raw mut begin, end, __ctx)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if __fields.__locale_specific_form_() != 0 {
            if Self::__parse_locale_specific_form___wrap_iter_const_i8_ptr(this, &raw mut begin)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if __fields.__clear_brackets_() != 0 {
            if Self::__parse_clear_brackets___wrap_iter_const_i8_ptr(this, &raw mut begin)
                && op_eq___wrap_iter_const_i8_ptr_ref(begin, end)
            {
                return begin;
            }
        }
        if __fields.__type_() != 0 {
            Self::__parse_type___wrap_iter_const_i8_ptr(this, &raw mut begin);
        }
        if __fields.__consume_all_() == 0 {
            return begin;
        }
        if !op_eq___wrap_iter_const_i8_ptr_ref(begin, end) && *begin.__Cr_op_deref_const_ec9da() as u8 != b'}' {
            __throw_format_error(c"The format specifier should consume the input or end with a '}'".as_ptr());
        }
        begin
    }

    #[inline]
    pub unsafe fn __validate(this: *const Self, __fields: __fields, __id: *const i8, __type_mask: u32) {
        if __fields.__sign_() == 0 && (*this).base.__sign_() != __sign_::__default {
            __throw_invalid_option_format_error(__id, c"sign".as_ptr());
        }
        if __fields.__alternate_form_() == 0 && (*this).base.__alternate_form_() {
            __throw_invalid_option_format_error(__id, c"alternate form".as_ptr());
        }
        if __fields.__zero_padding_() == 0 && (*this).base.__alignment_() == __alignment_::__zero_padding {
            __throw_invalid_option_format_error(__id, c"zero-padding".as_ptr());
        }
        if __fields.__precision_() == 0 && (*this).base.__precision_ != -1 {
            __throw_invalid_option_format_error(__id, c"precision".as_ptr());
        }
        if __fields.__locale_specific_form_() == 0 && (*this).base.__locale_specific_form_() {
            __throw_invalid_option_format_error(__id, c"locale-specific form".as_ptr());
        }
        if (__create_type_mask((*this).base.__type_) & __type_mask) == 0 {
            __throw_invalid_type_format_error(__id);
        }
    }

    #[inline]
    pub unsafe fn __get_parsed_std_specifications_format_context(
        self,
        __ctx: *mut format_context,
    ) -> __parsed_specifications_i8 {
        __parsed_specifications_i8 {
            __std_: {
                let mut v_1 = rt::room!(__std);
                v_1.bits = 0;
                v_1.set___alignment_(self.base.__alignment_());
                v_1.set___sign_(self.base.__sign_());
                v_1.set___alternate_form_(self.base.__alternate_form_());
                v_1.set___locale_specific_form_(self.base.__locale_specific_form_());
                v_1.__type_ = self.base.__type_;
                v_1
            },
            __width_: self.__get_width_format_context(__ctx),
            __precision_: self.__get_precision_format_context(__ctx),
            __fill_: self.base.__fill_,
        }
    }

    #[inline]
    pub unsafe fn __parse_alignment(this: *mut Self, __c: i8) -> bool {
        match __c {
            60 => {
                (*this).base.set___alignment_(__alignment_::__left);
                return true;
            }
            94 => {
                (*this).base.set___alignment_(__alignment_::__center);
                return true;
            }
            62 => {
                (*this).base.set___alignment_(__alignment_::__right);
                return true;
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn __validate_fill_character(this: *mut Self, __fill: i8) {
        // The forbidden fill characters all code points formed from a single code unit, thus the
        // check can be omitted when more code units are used.
        if __fill as u8 == b'{' {
            __throw_format_error(c"The fill option contains an invalid value".as_ptr());
        }
    }

    // range-fill and tuple-fill are identical
    #[inline]
    pub unsafe fn __parse_fill_align___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
        __end: __wrap_iter_const_i8_ptr,
    ) -> bool {
        rt::check!(!op_eq___wrap_iter_const_i8_ptr_ref(*__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"parser_std_format_spec.h:521: libc++ Hardening assertion __begin != __end failed: when called with an empty input the function will cause undefined behavior by evaluating data not in the input\n".as_ptr()));
        let mut view = __code_point_view_i8::new(*__begin, __end);
        let consumed = __code_point_view_i8::__consume(&raw mut view);
        if consumed.__status() != __consume_result::__ok {
            __throw_format_error(c"The format specifier contains malformed Unicode characters".as_ptr());
        }
        if __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_const_i8_ptr(view.__position(), __end),
            _CmpUnspecifiedParam { _empty: 0 },
        ) && Self::__parse_alignment(this, *view.__position().__Cr_op_deref_const_ec9da())
        {
            let code_units = op_sub_const_i8_ptr(view.__position(), *__begin);
            if code_units == 1 {
                // The forbidden fill characters all are code points encoded
                // in one code unit, thus the check can be omitted when more
                // code units are used.
                Self::__validate_fill_character(this, *(*__begin).__Cr_op_deref_const_ec9da());
            }
            copy_n_7aba(*__begin, code_units, &raw mut (*this).base.__fill_.__data[0]);
            __wrap_iter_const_i8_ptr::op_add_assign(__begin, code_units.wrapping_add(1));
            return true;
        }
        if !Self::__parse_alignment(this, *(*__begin).__Cr_op_deref_const_ec9da()) {
            return false;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_sign___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
    ) -> bool {
        match *(*__begin).__Cr_op_deref_const_ec9da() {
            45 => {
                (*this).base.set___sign_(__sign_::__minus);
            }
            43 => {
                (*this).base.set___sign_(__sign_::__plus);
            }
            32 => {
                (*this).base.set___sign_(__sign_::__space);
            }
            _ => return false,
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_alternate_form___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 != b'#' {
            return false;
        }
        (*this).base.set___alternate_form_(true);
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_zero_padding___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 != b'0' {
            return false;
        }
        if (*this).base.__alignment_() == __alignment_::__default {
            (*this).base.set___alignment_(__alignment_::__zero_padding);
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_width_73a5(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
        __end: __wrap_iter_const_i8_ptr,
        __ctx: *mut format_parse_context,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 == b'0' {
            __throw_format_error(c"The width option should not have a leading zero".as_ptr());
        }
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 == b'{' {
            let r = __parse_arg_id_6673(*__wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin), __end, __ctx);
            (*this).base.set___width_as_arg_(true);
            (*this).base.__width_ = r.__value as i32;
            *__begin = r.__last;
            return true;
        }
        if *(*__begin).__Cr_op_deref_const_ec9da() < b'0' as i8 || *(*__begin).__Cr_op_deref_const_ec9da() > b'9' as i8
        {
            return false;
        }
        let r_2 = __parse_number___wrap_iter_const_i8_ptr(*__begin, __end);
        (*this).base.__width_ = r_2.__value as i32;
        *__begin = r_2.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_precision_992e(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
        __end: __wrap_iter_const_i8_ptr,
        __ctx: *mut format_parse_context,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 != b'.' {
            return false;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        if op_eq___wrap_iter_const_i8_ptr_ref(*__begin, __end) {
            __throw_format_error(c"End of input while parsing format specifier precision".as_ptr());
        }
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 == b'{' {
            let arg_id = __parse_arg_id_6673(*__wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin), __end, __ctx);
            (*this).base.set___precision_as_arg_(true);
            (*this).base.__precision_ = arg_id.__value as i32;
            *__begin = arg_id.__last;
            return true;
        }
        if *(*__begin).__Cr_op_deref_const_ec9da() < b'0' as i8 || *(*__begin).__Cr_op_deref_const_ec9da() > b'9' as i8
        {
            __throw_format_error(c"The precision option does not contain a value or an argument index".as_ptr());
        }
        let r = __parse_number___wrap_iter_const_i8_ptr(*__begin, __end);
        (*this).base.__precision_ = r.__value as i32;
        (*this).base.set___precision_as_arg_(false);
        *__begin = r.__last;
        true
    }

    #[inline]
    pub unsafe fn __parse_locale_specific_form___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 != b'L' {
            return false;
        }
        (*this).base.set___locale_specific_form_(true);
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_clear_brackets___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __begin: *mut __wrap_iter_const_i8_ptr,
    ) -> bool {
        if *(*__begin).__Cr_op_deref_const_ec9da() as u8 != b'n' {
            return false;
        }
        (*this).base.set___clear_brackets_(true);
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
        true
    }

    #[inline]
    pub unsafe fn __parse_type___wrap_iter_const_i8_ptr(this: *mut Self, __begin: *mut __wrap_iter_const_i8_ptr) {
        // Determines the type. It does not validate whether the selected type is
        // valid. Most formatters have optional fields that are only allowed for
        // certain types. These parsers need to do validation after the type has
        // been parsed. So its easier to implement the validation for all types in
        // the specific parse function.
        match *(*__begin).__Cr_op_deref_const_ec9da() as u8 {
            b'A' => {
                (*this).base.__type_ = __type_::__hexfloat_upper_case;
            }
            b'B' => {
                (*this).base.__type_ = __type_::__binary_upper_case;
            }
            b'E' => {
                (*this).base.__type_ = __type_::__scientific_upper_case;
            }
            b'F' => {
                (*this).base.__type_ = __type_::__fixed_upper_case;
            }
            b'G' => {
                (*this).base.__type_ = __type_::__general_upper_case;
            }
            b'X' => {
                (*this).base.__type_ = __type_::__hexadecimal_upper_case;
            }
            b'a' => {
                (*this).base.__type_ = __type_::__hexfloat_lower_case;
            }
            b'b' => {
                (*this).base.__type_ = __type_::__binary_lower_case;
            }
            b'c' => {
                (*this).base.__type_ = __type_::__char;
            }
            b'd' => {
                (*this).base.__type_ = __type_::__decimal;
            }
            b'e' => {
                (*this).base.__type_ = __type_::__scientific_lower_case;
            }
            b'f' => {
                (*this).base.__type_ = __type_::__fixed_lower_case;
            }
            b'g' => {
                (*this).base.__type_ = __type_::__general_lower_case;
            }
            b'o' => {
                (*this).base.__type_ = __type_::__octal;
            }
            b'p' => {
                (*this).base.__type_ = __type_::__pointer_lower_case;
            }
            b'P' => {
                (*this).base.__type_ = __type_::__pointer_upper_case;
            }
            b's' => {
                (*this).base.__type_ = __type_::__string;
            }
            b'x' => {
                (*this).base.__type_ = __type_::__hexadecimal_lower_case;
            }
            _ => return,
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(__begin);
    }

    #[inline]
    pub unsafe fn __get_width_format_context(self, __ctx: *mut format_context) -> i32 {
        if !self.base.__width_as_arg_() {
            return self.base.__width_;
        }
        __substitute_arg_id_format_context(format_context::arg(__ctx, self.base.__width_ as usize)) as i32
    }

    #[inline]
    pub unsafe fn __get_precision_format_context(self, __ctx: *mut format_context) -> i32 {
        if !self.base.__precision_as_arg_() {
            return self.base.__precision_;
        }
        __substitute_arg_id_format_context(format_context::arg(__ctx, self.base.__precision_ as usize)) as i32
    }
}

#[inline]
pub unsafe fn __process_display_type_string(__type: __type) {
    match __type {
        __type_::__default | __type_::__string | __type_::__debug => {}
        _ => {
            __throw_format_error(
                c"The type option contains an invalid value for a string formatting argument".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn __process_display_type_bool_string_i8(__parser: *mut __parser_i8, __id: *const i8) {
    __parser_i8::__validate(__parser, __fields_bool, __id, u32::MAX);
    if (*__parser).base.__alignment_() == __alignment_::__default {
        (*__parser).base.set___alignment_(__alignment_::__left);
    }
}

#[inline]
pub unsafe fn __process_display_type_char_i8(__parser: *mut __parser_i8, __id: *const i8) {
    __process_display_type_bool_string_i8(__parser, __id);
}

#[inline]
pub unsafe fn __process_parsed_bool_i8(__parser: *mut __parser_i8, __id: *const i8) {
    match (*__parser).base.__type_ {
        __type_::__default | __type_::__string => {
            __process_display_type_bool_string_i8(__parser, __id);
        }
        __type_::__binary_lower_case
        | __type_::__binary_upper_case
        | __type_::__octal
        | __type_::__decimal
        | __type_::__hexadecimal_lower_case
        | __type_::__hexadecimal_upper_case => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_char_i8(__parser: *mut __parser_i8, __id: *const i8) {
    match (*__parser).base.__type_ {
        __type_::__default | __type_::__char | __type_::__debug => {
            __process_display_type_char_i8(__parser, __id);
        }
        __type_::__binary_lower_case
        | __type_::__binary_upper_case
        | __type_::__octal
        | __type_::__decimal
        | __type_::__hexadecimal_lower_case
        | __type_::__hexadecimal_upper_case => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_integer_i8(__parser: *mut __parser_i8, __id: *const i8) {
    match (*__parser).base.__type_ {
        __type_::__default
        | __type_::__binary_lower_case
        | __type_::__binary_upper_case
        | __type_::__octal
        | __type_::__decimal
        | __type_::__hexadecimal_lower_case
        | __type_::__hexadecimal_upper_case => {}
        __type_::__char => {
            __process_display_type_char_i8(__parser, __id);
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_parsed_floating_point_i8(__parser: *mut __parser_i8, __id: *const i8) {
    match (*__parser).base.__type_ {
        __type_::__default | __type_::__hexfloat_lower_case | __type_::__hexfloat_upper_case => {
            // Precision specific behavior will be handled later.
        }
        __type_::__scientific_lower_case
        | __type_::__scientific_upper_case
        | __type_::__fixed_lower_case
        | __type_::__fixed_upper_case
        | __type_::__general_lower_case
        | __type_::__general_upper_case => {
            if !(*__parser).base.__precision_as_arg_() && (*__parser).base.__precision_ == -1 {
                // Set the default precision for the call to to_chars.
                (*__parser).base.__precision_ = 6;
            }
        }
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[inline]
pub unsafe fn __process_display_type_pointer(__type: __type, __id: *const i8) {
    match __type {
        __type_::__default | __type_::__pointer_lower_case | __type_::__pointer_upper_case => {}
        _ => {
            __throw_invalid_type_format_error(__id);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __column_width_result___wrap_iter_const_i8_ptr {
    // The number of output columns.
    pub __width_: usize,
    // One beyond the last code unit used in the estimation.
    //
    // This limits the original output to fit in the wanted number of columns.
    pub __last_: __wrap_iter_const_i8_ptr,
}

// Since a column width can be two it's possible that the requested column
// width can't be achieved. Depending on the intended usage the policy can be
// selected.
// - When used as precision the maximum width may not be exceeded and the
//   result should be "rounded down" to the previous boundary.
// - When used as a width we're done once the minimum is reached, but
//   exceeding is not an issue. Rounding down is an issue since that will
//   result in writing fill characters. Therefore the result needs to be
//   "rounded up".
pub type __column_width_rounding = i32;
pub mod __column_width_rounding_ {
    pub const __down: i32 = 0;
    pub const __up: i32 = 1;
}

#[inline]
pub unsafe fn __estimate_column_width_grapheme_clustering___wrap_iter_const_i8_ptr(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result___wrap_iter_const_i8_ptr {
    let mut view = rt::room!(__extended_grapheme_cluster_view_i8);
    __extended_grapheme_cluster_view_i8::ctor(&raw mut view, __first, __last);
    let mut result = __column_width_result___wrap_iter_const_i8_ptr { __width_: 0, __last_: __first };
    while !op_eq___wrap_iter_const_i8_ptr_ref(result.__last_, __last) && result.__width_ <= __maximum {
        let cluster = __extended_grapheme_cluster_view_i8::__consume(&raw mut view);
        let width = __estimated_width(cluster.__code_point_);
        // When the next entry would exceed the maximum width the previous width
        // might be returned. For example when a width of 100 is requested the
        // returned width might be 99, since the next code point has an estimated
        // column width of 2. This depends on the rounding flag.
        // When the maximum is exceeded the loop will abort the next iteration.
        if __rounding == __column_width_rounding_::__down && result.__width_.wrapping_add(width as usize) > __maximum {
            return result;
        }
        result.__width_ = result.__width_.wrapping_add(width as usize);
        result.__last_ = cluster.__last_;
    }
    result
}

#[inline]
pub unsafe fn __is_ascii(__c: u32) -> bool { __c < 0x80 }

// Determines the number of output columns needed to render the input.
//
// \note When the scanner encounters malformed Unicode it acts as-if every
// code unit is a one column code point. Typically a terminal uses the same
// strategy and replaces every malformed code unit with a one column
// replacement character.
//
// \param __first    Points to the first element of the input range.
// \param __last     Points beyond the last element of the input range.
// \param __maximum  The maximum number of output columns. The returned number
//                   of estimated output columns will not exceed this value.
// \param __rounding Selects the rounding method.
//                   \c __down result.__width_ <= __maximum
//                   \c __up result.__width_ <= __maximum + 1
#[inline]
pub unsafe fn __estimate_column_width_i8___wrap_iter_const_i8_ptr(
    __str: string_view,
    mut __maximum: usize,
    __rounding: __column_width_rounding,
) -> __column_width_result___wrap_iter_const_i8_ptr {
    if __str.__Cr_empty_const_13357() || __maximum == 0 {
        return __column_width_result___wrap_iter_const_i8_ptr { __width_: 0, __last_: __str.__Cr_begin_const_61e5c() };
    }
    // ASCII has one caveat; when an ASCII character is followed by a non-ASCII
    // character they might be part of an extended grapheme cluster. For example:
    //   an ASCII letter and a COMBINING ACUTE ACCENT
    // The truncate should happen after the COMBINING ACUTE ACCENT. Therefore we
    // need to scan one code unit beyond the requested precision. When this code
    // unit is non-ASCII we omit the current code unit and let the Grapheme
    // clustering algorithm do its work.
    let mut it: __wrap_iter_const_i8_ptr = __str.__Cr_begin_const_61e5c();
    if __is_ascii(*it.__Cr_op_deref_const_ec9da() as u32) {
        loop {
            __maximum = __maximum.wrapping_sub(1);
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut it);
            if op_eq___wrap_iter_const_i8_ptr_ref(it, __str.__Cr_end_const_25be7()) {
                return __column_width_result___wrap_iter_const_i8_ptr {
                    __width_: __str.__Cr_size_const_ed89c(),
                    __last_: __str.__Cr_end_const_25be7(),
                };
            }
            if __maximum == 0 {
                if __is_ascii(*it.__Cr_op_deref_const_ec9da() as u32) {
                    return __column_width_result___wrap_iter_const_i8_ptr {
                        __width_: op_sub_const_i8_ptr(it, __str.__Cr_begin_const_61e5c()) as usize,
                        __last_: it,
                    };
                }
                break;
            }
            if !__is_ascii(*it.__Cr_op_deref_const_ec9da() as u32) {
                break;
            }
        }
        __wrap_iter_const_i8_ptr::op_dec(&raw mut it);
        __maximum = __maximum.wrapping_add(1);
    }
    let ascii_size = op_sub_const_i8_ptr(it, __str.__Cr_begin_const_61e5c());
    let mut result = __estimate_column_width_grapheme_clustering___wrap_iter_const_i8_ptr(
        it,
        __str.__Cr_end_const_25be7(),
        __maximum,
        __rounding,
    );
    result.__width_ = result.__width_.wrapping_add(ascii_size as usize);
    result
}
