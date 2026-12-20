// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags-impl.h

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::copies::lib::__optional::comparison::op_ne_bool_bool_0_optional_bool_ref;
use crate::src::flags::flags::FlagValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpers {
    pub _empty: u8,
}

impl FlagHelpers {
    #[inline]
    pub unsafe fn NormalizeChar(ch: i8) -> i8 { if ch as u8 == b'_' { b'-' as i8 } else { ch } }

    #[inline]
    pub unsafe fn FlagNamesCmp(a: *const i8, b: *const i8) -> i32 {
        let mut i: i32 = 0;
        let mut ac: i8 = 0;
        let mut bc: i8 = 0;
        loop {
            ac = Self::NormalizeChar(*a.offset(i as isize));
            bc = Self::NormalizeChar(*b.offset(i as isize));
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
    pub unsafe fn EqualNames(a: *const i8, b: *const i8) -> bool { Self::FlagNamesCmp(a, b) == 0 }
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
    pub unsafe fn new_bool(name: *const i8, negated: bool) -> Self { Self { name, negated } }

    #[inline]
    pub unsafe fn new(name: *const i8) -> Self {
        Self::new_bool(if *name.add(0) as u8 == b'!' { name.add(1) } else { name }, *name.add(0) as u8 == b'!')
    }
}

/// This structure represents a single entry in the flag system, with a pointer
/// to the actual flag, default value, comment, etc.  This is designed to be POD
/// initialized as to avoid requiring static constructors.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Flag {
    /// What type of flag, bool, int, or string.
    pub type_: Flag_FlagType,
    /// Pointer to the global flag variable.
    pub valptr_: *mut rt::c_void,
    /// Pointer to the default value.
    pub defptr_: *const rt::c_void,
    /// Does the flag own its string value?
    pub owns_ptr_: bool,
    pub set_by_: Flag_SetBy,
    /// Name of the flag implying this flag, if any.
    pub implied_by_: *const i8,
}

pub type Flag_FlagType = u32;
impl Flag {
    pub const TYPE_BOOL: Flag_FlagType = 0;
    pub const TYPE_MAYBE_BOOL: Flag_FlagType = 1;
    pub const TYPE_INT: Flag_FlagType = 2;
    pub const TYPE_UINT: Flag_FlagType = 3;
    pub const TYPE_UINT64: Flag_FlagType = 4;
    pub const TYPE_FLOAT: Flag_FlagType = 5;
    pub const TYPE_SIZE_T: Flag_FlagType = 6;
    pub const TYPE_STRING: Flag_FlagType = 7;
}

pub type Flag_SetBy = i32;
pub mod flag_set_by {
    pub const kDefault: i32 = 0;
    pub const kWeakImplication: i32 = 1;
    pub const kImplication: i32 = 2;
    pub const kCommandLine: i32 = 3;
}

impl Flag {
    #[inline]
    pub unsafe fn IsAnyImplication(this: *mut Self, set_by: Flag_SetBy) -> bool {
        set_by == flag_set_by::kWeakImplication || set_by == flag_set_by::kImplication
    }

    #[inline]
    pub unsafe fn type_(this: *const Self) -> Flag_FlagType { (*this).type_ }

    #[inline]
    pub unsafe fn PointsTo(this: *const Self, ptr: *const rt::c_void) -> bool {
        (*this).valptr_ as *const rt::c_void == ptr
    }

    #[inline]
    pub unsafe fn bool_variable(this: *const Self) -> bool { Self::GetValue_0_bool(this) }

    #[inline]
    pub unsafe fn set_bool_variable(this: *mut Self, value: bool, set_by: Flag_SetBy) {
        Self::SetValue_0_bool(this, value, set_by);
    }

    #[inline]
    pub unsafe fn maybe_bool_variable(this: *const Self) -> __Cr_optional_15d95<bool> {
        Self::GetValue_1_optional_bool(this)
    }

    #[inline]
    pub unsafe fn set_maybe_bool_variable(this: *mut Self, value: __Cr_optional_15d95<bool>, set_by: Flag_SetBy) {
        Self::SetValue_1_optional_bool(this, value, set_by);
    }

    #[inline]
    pub unsafe fn int_variable(this: *const Self) -> i32 { Self::GetValue_2_i32(this) }

    #[inline]
    pub unsafe fn set_int_variable(this: *mut Self, value: i32, set_by: Flag_SetBy) {
        Self::SetValue_2_i32(this, value, set_by);
    }

    #[inline]
    pub unsafe fn uint_variable(this: *const Self) -> u32 { Self::GetValue_3_u32(this) }

    #[inline]
    pub unsafe fn set_uint_variable(this: *mut Self, value: u32, set_by: Flag_SetBy) {
        Self::SetValue_3_u32(this, value, set_by);
    }

    #[inline]
    pub unsafe fn uint64_variable(this: *const Self) -> usize { Self::GetValue(this) }

    #[inline]
    pub unsafe fn set_uint64_variable(this: *mut Self, value: usize, set_by: Flag_SetBy) {
        Self::SetValue(this, value, set_by);
    }

    #[inline]
    pub unsafe fn float_variable(this: *const Self) -> f64 { Self::GetValue_5_f64(this) }

    #[inline]
    pub unsafe fn set_float_variable(this: *mut Self, value: f64, set_by: Flag_SetBy) {
        Self::SetValue_5_f64(this, value, set_by);
    }

    #[inline]
    pub unsafe fn size_t_variable(this: *const Self) -> usize { Self::GetValue(this) }

    #[inline]
    pub unsafe fn set_size_t_variable(this: *mut Self, value: usize, set_by: Flag_SetBy) {
        Self::SetValue(this, value, set_by);
    }

    #[inline]
    pub unsafe fn string_value(this: *const Self) -> *const i8 { Self::GetValue_7_const_i8_ptr(this) }

    #[inline]
    pub unsafe fn GetDefaultValue<T: Copy>(this: *const Self) -> T { *((*this).defptr_ as *const T) }

    #[inline]
    pub unsafe fn GetValue(this: *const Self) -> usize {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<usize>(this);
        }
        (*((*this).valptr_ as *const FlagValue<usize>)).to_usize()
    }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, new_value: usize, set_by: Flag_SetBy) {
        let mut change_flag = Self::GetValue(this) != new_value;
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<usize>::Overwrite_usize((*this).valptr_ as *mut FlagValue<usize>, new_value);
        }
    }

    #[inline]
    pub unsafe fn bool_default(this: *const Self) -> bool { Self::GetDefaultValue::<bool>(this) }

    #[inline]
    pub unsafe fn int_default(this: *const Self) -> i32 { Self::GetDefaultValue::<i32>(this) }

    #[inline]
    pub unsafe fn uint_default(this: *const Self) -> u32 { Self::GetDefaultValue::<u32>(this) }

    #[inline]
    pub unsafe fn uint64_default(this: *const Self) -> usize { Self::GetDefaultValue::<usize>(this) }

    #[inline]
    pub unsafe fn float_default(this: *const Self) -> f64 { Self::GetDefaultValue::<f64>(this) }

    #[inline]
    pub unsafe fn size_t_default(this: *const Self) -> usize { Self::GetDefaultValue::<usize>(this) }

    #[inline]
    pub unsafe fn string_default(this: *const Self) -> *const i8 { Self::GetDefaultValue::<*const i8>(this) }

    #[inline]
    pub unsafe fn IsReadOnly(this: *const Self) -> bool {
        // See the FLAG_READONLY definition for FLAG_MODE_META.
        (*this).valptr_.is_null()
    }

    #[inline]
    pub unsafe fn GetValue_0_bool(this: *const Self) -> bool {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<bool>(this);
        }
        (*((*this).valptr_ as *const FlagValue<bool>)).to_bool()
    }

    #[inline]
    pub unsafe fn GetValue_5_f64(this: *const Self) -> f64 {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<f64>(this);
        }
        (*((*this).valptr_ as *const FlagValue<f64>)).to_f64()
    }

    #[inline]
    pub unsafe fn GetValue_2_i32(this: *const Self) -> i32 {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<i32>(this);
        }
        (*((*this).valptr_ as *const FlagValue<i32>)).to_i32()
    }

    #[inline]
    pub unsafe fn GetValue_1_optional_bool(this: *const Self) -> __Cr_optional_15d95<bool> {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<__Cr_optional_15d95<bool>>(this);
        }
        (*((*this).valptr_ as *const FlagValue<__Cr_optional_15d95<bool>>)).to_optional_bool()
    }

    #[inline]
    pub unsafe fn GetValue_7_const_i8_ptr(this: *const Self) -> *const i8 {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<*const i8>(this);
        }
        (*((*this).valptr_ as *const FlagValue<*const i8>)).to_i8_ptr()
    }

    #[inline]
    pub unsafe fn GetValue_3_u32(this: *const Self) -> u32 {
        if Self::IsReadOnly(this) {
            return Self::GetDefaultValue::<u32>(this);
        }
        (*((*this).valptr_ as *const FlagValue<u32>)).to_u32()
    }

    #[inline]
    pub unsafe fn SetValue_0_bool(this: *mut Self, new_value: bool, set_by: Flag_SetBy) {
        let mut change_flag = Self::GetValue_0_bool(this) != new_value;
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<bool>::Overwrite_bool((*this).valptr_ as *mut FlagValue<bool>, new_value);
        }
    }

    #[inline]
    pub unsafe fn SetValue_5_f64(this: *mut Self, new_value: f64, set_by: Flag_SetBy) {
        let mut change_flag = Self::GetValue_5_f64(this) != new_value;
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<f64>::Overwrite((*this).valptr_ as *mut FlagValue<f64>, new_value);
        }
    }

    #[inline]
    pub unsafe fn SetValue_2_i32(this: *mut Self, new_value: i32, set_by: Flag_SetBy) {
        let mut change_flag = Self::GetValue_2_i32(this) != new_value;
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<i32>::Overwrite_i32((*this).valptr_ as *mut FlagValue<i32>, new_value);
        }
    }

    #[inline]
    pub unsafe fn SetValue_1_optional_bool(this: *mut Self, new_value: __Cr_optional_15d95<bool>, set_by: Flag_SetBy) {
        let mut change_flag =
            op_ne_bool_bool_0_optional_bool_ref(&Self::GetValue_1_optional_bool(this), &raw const new_value);
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<__Cr_optional_15d95<bool>>::Overwrite_optional_bool(
                (*this).valptr_ as *mut FlagValue<__Cr_optional_15d95<bool>>,
                new_value,
            );
        }
    }

    #[inline]
    pub unsafe fn SetValue_3_u32(this: *mut Self, new_value: u32, set_by: Flag_SetBy) {
        let mut change_flag = Self::GetValue_3_u32(this) != new_value;
        change_flag = Self::CheckFlagChange(this, set_by, change_flag, std::ptr::null::<i8>());
        if change_flag {
            FlagValue::<u32>::Overwrite_u32((*this).valptr_ as *mut FlagValue<u32>, new_value);
        }
    }
}
