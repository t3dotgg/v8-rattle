// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal-inl.h, src/numbers/integer-literal.h

use crate::lib::optional;
use crate::lib::optional::{NULLOPT, __optional_move_assign_base, optional_2};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteral {
    pub negative: bool,
    pub absolute_value: usize,
}

impl IntegerLiteral {
    #[inline]
    pub unsafe fn with_negative(negative: bool, absolute_value: usize) -> Self {
        let mut this = Self { negative, absolute_value };
        if absolute_value == 0 {
            this.negative = false;
        }
        this
    }

    #[inline]
    pub unsafe fn new<T: Copy>(value: T) -> Self
    where
        Self: New<T>,
    {
        <Self as New<T>>::new(value, true)
    }

    #[inline]
    pub unsafe fn try_to<T: Copy>(self) -> optional_2<T>
    where
        Self: IsRepresentableAs<T> + To<T>,
        __optional_move_assign_base<T>: optional::New,
    {
        if !<Self as IsRepresentableAs<T>>::is_representable_as(&self) {
            return optional_2::<T>::from_nullopt_t(NULLOPT);
        }
        optional_2::from_value(<Self as To<T>>::to(&self))
    }

    #[inline]
    pub unsafe fn is_negative(self) -> bool { self.negative }

    #[inline]
    pub unsafe fn absolute_value(self) -> usize { self.absolute_value }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as i32
    }

    #[inline]
    pub unsafe fn to_usize(self) -> usize {
        // DCHECK(IsRepresentableAs<T>());
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v
    }

    #[inline]
    pub unsafe fn compare(self, other: Self) -> i32 {
        if self.absolute_value == other.absolute_value {
            if self.absolute_value == 0 || self.negative == other.negative {
                return 0;
            }
            if self.negative { -1 } else { 1 }
        } else if self.absolute_value < other.absolute_value {
            if other.negative { 1 } else { -1 }
        } else if self.negative {
            -1
        } else {
            1
        }
    }

    #[inline]
    pub unsafe fn with_perform_dcheck_usize(value: usize, perform_dcheck: bool) -> Self {
        let mut this = Self { negative: false, absolute_value: value };
        if value < 0 {
            this.negative = true;
            this.absolute_value = (!this.absolute_value).wrapping_add(1);
        }
        this
    }
}

pub trait New<T>: Sized {
    unsafe fn new(value: T, perform_dcheck: bool) -> IntegerLiteral;
}

#[cfg(feature = "torque_base")]
rt::forward!(IntegerLiteral as IsRepresentableAs<i32>: is_representable_as(self) -> bool = Self::is_representable_as_i32);
#[cfg(feature = "torque_base")]
rt::forward!(IntegerLiteral as IsRepresentableAs<usize>: is_representable_as(self) -> bool = Self::is_representable_as_usize);
rt::forward!(IntegerLiteral as To<i32>: to(self) -> i32 = Self::to_i32);
rt::forward!(IntegerLiteral as To<usize>: to(self) -> usize = Self::to_usize);

pub trait IsRepresentableAs<T>: Sized {
    unsafe fn is_representable_as(&self) -> bool;
}

pub trait To<T>: Sized {
    unsafe fn to(&self) -> T;
}

#[cfg(feature = "torque_base")]
rt::forward!(IntegerLiteral as New<i32>: new(value: i32, perform_dcheck: bool) -> Self = Self::with_perform_dcheck_i32);
#[cfg(feature = "builtins")]
rt::forward!(IntegerLiteral as New<isize>: new(value: isize, perform_dcheck: bool) -> Self = Self::with_perform_dcheck_isize);
rt::forward!(IntegerLiteral as New<usize>: new(value: usize, perform_dcheck: bool) -> Self = Self::with_perform_dcheck_usize);

#[inline]
pub unsafe fn eq(x: IntegerLiteral, y: IntegerLiteral) -> bool { x.compare(y) == 0 }

#[inline]
// DCHECK(!x.is_negative());
// DCHECK(!y.is_negative());
pub unsafe fn bitor(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::with_negative(false, x.absolute_value() | y.absolute_value())
}

#[inline]
// DCHECK(!y.is_negative());
// DCHECK_LT(y.absolute_value(), sizeof(uint64_t) * BITS_PER_BYTE);
pub unsafe fn shl(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_shl(y.absolute_value() as u32))
}

#[inline]
pub unsafe fn add(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    if x.is_negative() == y.is_negative() {
        rt::dcheck!(x.absolute_value().wrapping_add(y.absolute_value()) >= x.absolute_value());
        return IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_add(y.absolute_value()));
    }
    if x.absolute_value() >= y.absolute_value() {
        return IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_sub(y.absolute_value()));
    }
    IntegerLiteral::with_negative(!x.is_negative(), y.absolute_value().wrapping_sub(x.absolute_value()))
}
