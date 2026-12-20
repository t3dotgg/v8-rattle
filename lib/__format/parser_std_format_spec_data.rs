// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__format/parser_std_format_spec_data.h

pub type __alignment = u8;
pub mod __alignment_ {
    /// No alignment is set in the format string.
    pub const __default: u8 = 0;
    pub const __left: u8 = 1;
    pub const __center: u8 = 2;
    pub const __right: u8 = 3;
    pub const __zero_padding: u8 = 4;
}

pub type __sign = u8;
pub mod __sign_ {
    /// No sign is set in the format string.
    ///
    /// The sign isn't allowed for certain format-types. By using this value
    /// it's possible to detect whether or not the user explicitly set the sign
    /// flag. For formatting purposes it behaves the same as \ref __minus.
    pub const __default: u8 = 0;
    pub const __minus: u8 = 1;
    pub const __plus: u8 = 2;
    pub const __space: u8 = 3;
}

pub type __type = u8;
pub mod __type_ {
    pub const __default: u8 = 0;
    pub const __string: u8 = 1;
    pub const __binary_lower_case: u8 = 2;
    pub const __binary_upper_case: u8 = 3;
    pub const __octal: u8 = 4;
    pub const __decimal: u8 = 5;
    pub const __hexadecimal_lower_case: u8 = 6;
    pub const __hexadecimal_upper_case: u8 = 7;
    pub const __pointer_lower_case: u8 = 8;
    pub const __pointer_upper_case: u8 = 9;
    pub const __char: u8 = 10;
    pub const __hexfloat_lower_case: u8 = 11;
    pub const __hexfloat_upper_case: u8 = 12;
    pub const __scientific_lower_case: u8 = 13;
    pub const __scientific_upper_case: u8 = 14;
    pub const __fixed_lower_case: u8 = 15;
    pub const __fixed_upper_case: u8 = 16;
    pub const __general_lower_case: u8 = 17;
    pub const __general_upper_case: u8 = 18;
    pub const __debug: u8 = 19;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __code_point_i8 {
    pub __data: [i8; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __parser_data_i8 {
    pub bits_0: u8,
    pub __type_: __type,
    pub bits_2: u8,
    pub bits_3: u8,
    /// The requested width, either the value or the arg-id.
    pub __width_: i32,
    /// The requested precision, either the value or the arg-id.
    pub __precision_: i32,
    pub __fill_: __code_point_i8,
}

impl __parser_data_i8 {
    #[inline(always)]
    pub unsafe fn __alignment_(&self) -> __alignment { rt::bits_get(&raw const self.bits_0, 0, 3) as __alignment }

    #[inline(always)]
    pub unsafe fn set___alignment_(&mut self, value: __alignment) {
        rt::bits_set(&raw mut self.bits_0, 0, 3, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __sign_(&self) -> __sign { rt::bits_get(&raw const self.bits_0, 3, 2) as __sign }

    #[inline(always)]
    pub unsafe fn set___sign_(&mut self, value: __sign) { rt::bits_set(&raw mut self.bits_0, 3, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __alternate_form_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___alternate_form_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 5, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __locale_specific_form_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___locale_specific_form_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 6, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn __clear_brackets_(&self) -> bool { rt::bits_get(&raw const self.bits_0, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___clear_brackets_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_0, 7, 1, value as u8)
    }

    /// These flags are only used for formatting chrono. Since the struct has
    /// padding space left it's added to this structure.
    #[inline(always)]
    pub unsafe fn __hour_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___hour_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 0, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_name_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_name_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 1, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __weekday_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___weekday_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __day_of_year_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___day_of_year_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __week_of_year_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___week_of_year_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 4, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __month_name_(&self) -> bool { rt::bits_get(&raw const self.bits_2, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___month_name_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_2, 5, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_0_(&self) -> u8 { rt::bits_get(&raw const self.bits_2, 6, 2) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_0_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_2, 6, 2, value as u8) }

    #[inline(always)]
    pub unsafe fn __reserved_1_(&self) -> u8 { rt::bits_get(&raw const self.bits_3, 0, 6) as u8 }

    #[inline(always)]
    pub unsafe fn set___reserved_1_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits_3, 0, 6, value as u8) }

    /// These two flags are only used internally and not part of the
    /// __parsed_specifications. Therefore put them at the end.
    #[inline(always)]
    pub unsafe fn __width_as_arg_(&self) -> bool { rt::bits_get(&raw const self.bits_3, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___width_as_arg_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_3, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn __precision_as_arg_(&self) -> bool { rt::bits_get(&raw const self.bits_3, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set___precision_as_arg_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_3, 7, 1, value as u8)
    }
}

impl __parser_data_i8 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            bits_0: 0,
            __type_: __type_::__default,
            bits_2: 0,
            bits_3: 0,
            __width_: 0,
            __precision_: -1,
            __fill_: __code_point_i8 { __data: [b' ' as i8, 0, 0, 0] },
        }
    }
}
