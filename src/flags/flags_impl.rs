// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags-impl.h

use crate::lib::optional::optional_2;
use crate::src::copies::lib::optional::ne_bool;
use crate::src::flags::flags::FlagValue;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagHelpers {
    pub _empty: u8,
}

impl FlagHelpers {
    #[inline]
    pub unsafe fn normalize_char(ch: i8) -> i8 { if ch as u8 == b'_' { b'-' as i8 } else { ch } }

    #[inline]
    pub unsafe fn flag_names_cmp(a: Ptr<i8>, b: Ptr<i8>) -> i32 {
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
    pub unsafe fn equal_names(a: Ptr<i8>, b: Ptr<i8>) -> bool { Self::flag_names_cmp(a, b) == 0 }
}

/// Helper struct for printing normalized flag names.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagName {
    pub name: Ptr<i8>,
    pub negated: bool,
}

impl FlagName {
    #[inline]
    // DCHECK_NE('\0', name[0]);
    // DCHECK_NE('!', name[0]);
    pub unsafe fn with_negated(name: Ptr<i8>, negated: bool) -> Self { Self { name, negated } }

    #[inline]
    pub unsafe fn new(name: Ptr<i8>) -> Self {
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
    pub valptr: Ptr<rt::c_void>,
    /// Pointer to the default value.
    pub defptr: Ptr<rt::c_void>,
    /// Does the flag own its string value?
    pub owns_ptr: bool,
    pub set_by: SetBy,
    /// Name of the flag implying this flag, if any.
    pub implied_by: Ptr<i8>,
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
    pub unsafe fn is_any_implication(&self, set_by: SetBy) -> bool {
        matches!(set_by, SetBy::WeakImplication | SetBy::Implication)
    }

    #[inline]
    pub unsafe fn type_(&self) -> FlagType { self.type_ }

    #[inline]
    pub unsafe fn points_to(&self, ptr: Ptr<rt::c_void>) -> bool { self.valptr == ptr }

    #[inline]
    pub unsafe fn bool_variable(&self) -> bool { self.get_value::<bool>() }

    #[inline]
    pub unsafe fn set_bool_variable(&self, value: bool, set_by: SetBy) { self.set_value_type_bool(value, set_by); }

    #[inline]
    pub unsafe fn maybe_bool_variable(&self) -> optional_2<bool> { self.get_value::<optional_2<bool>>() }

    #[inline]
    pub unsafe fn set_maybe_bool_variable(&self, value: optional_2<bool>, set_by: SetBy) {
        self.set_value_type_maybe_bool(value, set_by);
    }

    #[inline]
    pub unsafe fn int_variable(&self) -> i32 { self.get_value::<i32>() }

    #[inline]
    pub unsafe fn set_int_variable(&self, value: i32, set_by: SetBy) { self.set_value_type_int(value, set_by); }

    #[inline]
    pub unsafe fn uint_variable(&self) -> u32 { self.get_value::<u32>() }

    #[inline]
    pub unsafe fn set_uint_variable(&self, value: u32, set_by: SetBy) { self.set_value_type_uint(value, set_by); }

    #[inline]
    pub unsafe fn uint64_variable(&self) -> usize { self.get_value::<usize>() }

    #[inline]
    pub unsafe fn set_uint64_variable(&self, value: usize, set_by: SetBy) { self.set_value(value, set_by); }

    #[inline]
    pub unsafe fn float_variable(&self) -> f64 { self.get_value::<f64>() }

    #[inline]
    pub unsafe fn set_float_variable(&self, value: f64, set_by: SetBy) { self.set_value_type_float(value, set_by); }

    #[inline]
    pub unsafe fn size_t_variable(&self) -> usize { self.get_value::<usize>() }

    #[inline]
    pub unsafe fn set_size_t_variable(&self, value: usize, set_by: SetBy) { self.set_value(value, set_by); }

    #[inline]
    pub unsafe fn string_value(&self) -> Ptr<i8> { self.get_value::<Ptr<i8>>() }

    #[inline]
    pub unsafe fn get_default_value<T: Copy>(&self) -> T { *self.defptr.cast::<T>() }

    #[inline]
    pub unsafe fn get_value<T: Copy>(&self) -> T {
        // DCHECK_EQ(flag_type, type_);
        if self.is_read_only() {
            return self.get_default_value::<T>();
        }
        self.valptr.cast::<FlagValue<T>>().to_value()
    }

    #[inline]
    pub unsafe fn set_value(&self, new_value: usize, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = self.get_value::<usize>() != new_value;
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<usize>>().overwrite(new_value);
        }
    }

    #[inline]
    // DCHECK_EQ(TYPE_BOOL, type_);
    pub unsafe fn bool_default(&self) -> bool { self.get_default_value::<bool>() }

    #[inline]
    // DCHECK_EQ(TYPE_INT, type_);
    pub unsafe fn int_default(&self) -> i32 { self.get_default_value::<i32>() }

    #[inline]
    // DCHECK_EQ(TYPE_UINT, type_);
    pub unsafe fn uint_default(&self) -> u32 { self.get_default_value::<u32>() }

    #[inline]
    // DCHECK_EQ(TYPE_UINT64, type_);
    pub unsafe fn uint64_default(&self) -> usize { self.get_default_value::<usize>() }

    #[inline]
    // DCHECK_EQ(TYPE_FLOAT, type_);
    pub unsafe fn float_default(&self) -> f64 { self.get_default_value::<f64>() }

    #[inline]
    // DCHECK_EQ(TYPE_SIZE_T, type_);
    pub unsafe fn size_t_default(&self) -> usize { self.get_default_value::<usize>() }

    #[inline]
    // DCHECK_EQ(TYPE_STRING, type_);
    pub unsafe fn string_default(&self) -> Ptr<i8> { self.get_default_value::<Ptr<i8>>() }

    #[inline]
    pub unsafe fn is_read_only(&self) -> bool {
        // See the FLAG_READONLY definition for FLAG_MODE_META.
        self.valptr.is_null()
    }

    #[inline]
    pub unsafe fn set_value_type_bool(&self, new_value: bool, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = self.get_value::<bool>() != new_value;
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<bool>>().overwrite(new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_float(&self, new_value: f64, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = self.get_value::<f64>() != new_value;
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<f64>>().overwrite(new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_int(&self, new_value: i32, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = self.get_value::<i32>() != new_value;
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<i32>>().overwrite(new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_maybe_bool(&self, new_value: optional_2<bool>, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = ne_bool(Ptr::to(&mut self.get_value::<optional_2<bool>>()), new_value.p());
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<optional_2<bool>>>().overwrite(new_value);
        }
    }

    #[inline]
    pub unsafe fn set_value_type_uint(&self, new_value: u32, set_by: SetBy) {
        // DCHECK_EQ(flag_type, type_);
        let mut change_flag = self.get_value::<u32>() != new_value;
        change_flag = self.check_flag_change(set_by, change_flag, Ptr::null());
        if change_flag {
            // DCHECK(!is_read_only());
            self.valptr.cast::<FlagValue<u32>>().overwrite(new_value);
        }
    }
}
