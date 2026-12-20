// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::base::flags::{Flags, FlagsFooEnum};
use crate::src::torque::constants::{AbstractTypeFlag, ClassFlag, StructFlag};
use crate::src::torque::cpp_builder::FunctionFlag;
use crate::src::torque::declarable::BuiltinFlag;
use crate::src::torque::implementation_visitor::FieldSectionType;
use crate::src::torque::types::ClassificationFlag;

impl Flags<FieldSectionType, u32> {
    #[inline]
    pub unsafe fn from_flag_field_section_type(flag: FieldSectionType) -> Self {
        Self { mask: flag as u32, _of: std::marker::PhantomData }
    }
}

impl Flags<AbstractTypeFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_abstract_type_flag(flag: AbstractTypeFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<BuiltinFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_builtin_flag(flag: BuiltinFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<ClassFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_class_flag(flag: ClassFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<StructFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_struct_flag(flag: StructFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }
}

impl Flags<ClassificationFlag, i32> {
    #[inline]
    pub unsafe fn from_flag_classification_flag(flag: ClassificationFlag) -> Self {
        Self { mask: flag as i32, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn eq_3(self, flag: ClassificationFlag) -> bool { self.mask == flag as i32 }
}

impl FlagsFooEnum {
    #[inline]
    pub unsafe fn eq_3(self, flag: FunctionFlag) -> bool { self.mask == flag }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_2(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::bitor_assign_2(this, *flags);
        }
        Self::bitand_assign_flags(this, (*flags).bitnot())
    }
}

#[inline]
pub unsafe fn bitor(
    flags1: Flags<AbstractTypeFlag, i32>,
    flags2: Flags<AbstractTypeFlag, i32>,
) -> Flags<AbstractTypeFlag, i32> {
    <Flags<AbstractTypeFlag, i32>>::with_mask(flags1.mask | flags2.mask)
}
