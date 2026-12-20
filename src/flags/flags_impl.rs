// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags-impl.h

use crate::lib::optional::optional;
use crate::src::copies::lib::optional::ne_bool;
use crate::src::flags::flags::FlagValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpers {
    pub _empty: u8,
}

impl FlagHelpers {
    #[inline]
    pub unsafe fn normalize_char(ch: i8) -> i8 { if ch as u8 == b'_' { b'-' as i8 } else { ch } }

    #[inline]
    pub unsafe fn flag_names_cmp(a: *const i8, b: *const i8) -> i32 {
        let mut i: i32 = 0;
        let mut ac: i8 = 0;
        let mut bc: i8 = 0;
        loop {
            ac = Self::normalize_char(*a.offset(i as isize));
            bc = Self::normalize_char(*b.offset(i as isize));
            if ac < bc {
                return -1;
            }
            if ac > bc {
                return 1;
            }
            i = i.wrapping_add(1);
            if ac == 0 {
                break;
            }
        }
        0
    }

    #[inline]
    pub unsafe fn equal_names(a: *const i8, b: *const i8) -> bool { Self::flag_names_cmp(a, b) == 0 }
}

/// Helper struct for printing normalized flag names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagName {
    pub name: *const i8,
    pub negated: bool,
}

impl FlagName {
    #[inline]
    pub unsafe fn with_negated(name: *const i8, negated: bool) -> Self { Self { name, negated } }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        Self::with_negated(if *name.add(0) as u8 == b'!' { name.add(1) } else { name }, *name.add(0) as u8 == b'!')
    }
}

/// This structure represents a single entry in the flag system, with a pointer
/// to the actual flag, default value, comment, etc.  This is designed to be POD
/// initialized as to avoid requiring static constructors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag {
    /// What type of flag, bool, int, or string.
    pub type_: FlagType,
    /// Pointer to the global flag variable.
    pub valptr: *mut rt::c_void,
    /// Pointer to the default value.
    pub defptr: *const rt::c_void,
    /// Does the flag own its string value?
    pub owns_ptr: bool,
    pub set_by: SetBy,
    /// Name of the flag implying this flag, if any.
    pub implied_by: *const i8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlagType {
    TYPE_BOOL,
    TYPE_MAYBE_BOOL,
    TYPE_INT,
    TYPE_UINT,
    TYPE_UINT64,
    TYPE_FLOAT,
    TYPE_SIZE_T,
    TYPE_STRING,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SetBy {
    Default,
    WeakImplication,
    Implication,
    CommandLine,
}

impl Flag {
    #[inline]
    pub unsafe fn is_any_implication(this: *mut Self, set_by: SetBy) -> bool {
        matches!(set_by, SetBy::WeakImplication | SetBy::Implication)
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> FlagType { (*this).type_ }

    #[inline]
    pub unsafe fn points_to(this: *const Self, ptr: *const rt::c_void) -> bool {
        (*this).valptr as *const rt::c_void == ptr
    }

    #[inline]
    pub unsafe fn bool_variable(this: *const Self) -> bool { Self::get_value_type_bool(this) }

    #[inline]
    pub unsafe fn set_bool_variable(this: *mut Self, value: bool, set_by: SetBy) {
        Self::set_value_type_bool(this, value, set_by);
    }

    #[inline]
    pub unsafe fn maybe_bool_variable(this: *const Self) -> optional<bool> { Self::get_value_type_maybe_bool(this) }

    #[inline]
    pub unsafe fn set_maybe_bool_variable(this: *mut Self, value: optional<bool>, set_by: SetBy) {
        Self::set_value_type_maybe_bool(this, value, set_by);
    }

    #[inline]
    pub unsafe fn int_variable(this: *const Self) -> i32 { Self::get_value_type_int(this) }

    #[inline]
    pub unsafe fn set_int_variable(this: *mut Self, value: i32, set_by: SetBy) {
        Self::set_value_type_int(this, value, set_by);
    }

    #[inline]
    pub unsafe fn uint_variable(this: *const Self) -> u32 { Self::get_value_type_uint(this) }

    #[inline]
    pub unsafe fn set_uint_variable(this: *mut Self, value: u32, set_by: SetBy) {
        Self::set_value_type_uint(this, value, set_by);
    }

    #[inline]
    pub unsafe fn uint64_variable(this: *const Self) -> usize { Self::get_value(this) }

    #[inline]
    pub unsafe fn set_uint64_variable(this: *mut Self, value: usize, set_by: SetBy) {
        Self::set_value(this, value, set_by);
    }

    #[inline]
    pub unsafe fn float_variable(this: *const Self) -> f64 { Self::get_value_type_float(this) }

    #[inline]
    pub unsafe fn set_float_variable(this: *mut Self, value: f64, set_by: SetBy) {
        Self::set_value_type_float(this, value, set_by);
    }

    #[inline]
    pub unsafe fn size_t_variable(this: *const Self) -> usize { Self::get_value(this) }

    #[inline]
    pub unsafe fn set_size_t_variable(this: *mut Self, value: usize, set_by: SetBy) {
        Self::set_value(this, value, set_by);
    }

    #[inline]
    pub unsafe fn string_value(this: *const Self) -> *const i8 { Self::get_value_type_string(this) }

    #[inline]
    pub unsafe fn get_default_value<T: Copy>(this: *const Self) -> T { *((*this).defptr as *const T) }

    #[inline]
    pub unsafe fn get_value(this: *const Self) -> usize {
        if Self::is_read_only(this) {
            return Self::get_default_value::<usize>(this);
        }
        (*((*this).valptr as *const FlagValue<usize>)).to_usize()
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, new_value: usize, set_by: SetBy) {
        let mut change_flag = Self::get_value(this) != new_value;
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<usize>::overwrite((*this).valptr as *mut FlagValue<usize>, new_value);
        }
    }

    #[inline]
    pub unsafe fn bool_default(this: *const Self) -> bool { Self::get_default_value::<bool>(this) }

    #[inline]
    pub unsafe fn int_default(this: *const Self) -> i32 { Self::get_default_value::<i32>(this) }

    #[inline]
    pub unsafe fn uint_default(this: *const Self) -> u32 { Self::get_default_value::<u32>(this) }

    #[inline]
    pub unsafe fn uint64_default(this: *const Self) -> usize { Self::get_default_value::<usize>(this) }

    #[inline]
    pub unsafe fn float_default(this: *const Self) -> f64 { Self::get_default_value::<f64>(this) }

    #[inline]
    pub unsafe fn size_t_default(this: *const Self) -> usize { Self::get_default_value::<usize>(this) }

    #[inline]
    pub unsafe fn string_default(this: *const Self) -> *const i8 { Self::get_default_value::<*const i8>(this) }

    #[inline]
    pub unsafe fn is_read_only(this: *const Self) -> bool {
        // See the FLAG_READONLY definition for FLAG_MODE_META.
        (*this).valptr.is_null()
    }

    #[inline]
    pub unsafe fn get_value_type_bool(this: *const Self) -> bool {
        if Self::is_read_only(this) {
            return Self::get_default_value::<bool>(this);
        }
        (*((*this).valptr as *const FlagValue<bool>)).to_bool()
    }

    #[inline]
    pub unsafe fn get_value_type_float(this: *const Self) -> f64 {
        if Self::is_read_only(this) {
            return Self::get_default_value::<f64>(this);
        }
        (*((*this).valptr as *const FlagValue<f64>)).to_f64()
    }

    #[inline]
    pub unsafe fn get_value_type_int(this: *const Self) -> i32 {
        if Self::is_read_only(this) {
            return Self::get_default_value::<i32>(this);
        }
        (*((*this).valptr as *const FlagValue<i32>)).to_i32()
    }

    #[inline]
    pub unsafe fn get_value_type_maybe_bool(this: *const Self) -> optional<bool> {
        if Self::is_read_only(this) {
            return Self::get_default_value::<optional<bool>>(this);
        }
        (*((*this).valptr as *const FlagValue<optional<bool>>)).to_bool_optional()
    }

    #[inline]
    pub unsafe fn get_value_type_string(this: *const Self) -> *const i8 {
        if Self::is_read_only(this) {
            return Self::get_default_value::<*const i8>(this);
        }
        (*((*this).valptr as *const FlagValue<*const i8>)).to_str()
    }

    #[inline]
    pub unsafe fn get_value_type_uint(this: *const Self) -> u32 {
        if Self::is_read_only(this) {
            return Self::get_default_value::<u32>(this);
        }
        (*((*this).valptr as *const FlagValue<u32>)).to_u32()
    }

    #[inline]
    pub unsafe fn set_value_type_bool(this: *mut Self, new_value: bool, set_by: SetBy) {
        let mut change_flag = Self::get_value_type_bool(this) != new_value;
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<bool>::overwrite((*this).valptr as *mut FlagValue<bool>, new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_float(this: *mut Self, new_value: f64, set_by: SetBy) {
        let mut change_flag = Self::get_value_type_float(this) != new_value;
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<f64>::overwrite((*this).valptr as *mut FlagValue<f64>, new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_int(this: *mut Self, new_value: i32, set_by: SetBy) {
        let mut change_flag = Self::get_value_type_int(this) != new_value;
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<i32>::overwrite((*this).valptr as *mut FlagValue<i32>, new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_maybe_bool(this: *mut Self, new_value: optional<bool>, set_by: SetBy) {
        let mut change_flag = ne_bool(&Self::get_value_type_maybe_bool(this), &raw const new_value);
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<optional<bool>>::overwrite((*this).valptr as *mut FlagValue<optional<bool>>, new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_uint(this: *mut Self, new_value: u32, set_by: SetBy) {
        let mut change_flag = Self::get_value_type_uint(this) != new_value;
        change_flag = Self::check_flag_change(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<u32>::overwrite((*this).valptr as *mut FlagValue<u32>, new_value);
        }
    }
}
