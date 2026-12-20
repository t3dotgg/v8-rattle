// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal-inl.h, src/numbers/integer-literal.h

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
    pub unsafe fn is_negative(self) -> bool { self.negative }

    #[inline]
    pub unsafe fn absolute_value(self) -> usize { self.absolute_value }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 {
        let mut v = self.absolute_value;
        if self.negative {
            v = (!v).wrapping_add(1);
        }
        v as i32
    }

    #[inline]
    pub unsafe fn to_usize(self) -> usize {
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
impl New<i32> for IntegerLiteral {
    #[inline(always)]
    unsafe fn new(value: i32, perform_dcheck: bool) -> Self {
        IntegerLiteral::with_perform_dcheck_i32(value, perform_dcheck)
    }
}

#[cfg(feature = "builtins")]
impl New<isize> for IntegerLiteral {
    #[inline(always)]
    unsafe fn new(value: isize, perform_dcheck: bool) -> Self {
        IntegerLiteral::with_perform_dcheck_isize(value, perform_dcheck)
    }
}

impl New<usize> for IntegerLiteral {
    #[inline(always)]
    unsafe fn new(value: usize, perform_dcheck: bool) -> Self {
        IntegerLiteral::with_perform_dcheck_usize(value, perform_dcheck)
    }
}

#[inline]
pub unsafe fn eq(x: IntegerLiteral, y: IntegerLiteral) -> bool { x.compare(y) == 0 }

#[inline]
pub unsafe fn bitor(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::with_negative(false, x.absolute_value() | y.absolute_value())
}

#[inline]
pub unsafe fn shl(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_shl(y.absolute_value() as u32))
}

#[inline]
pub unsafe fn add(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    if x.is_negative() == y.is_negative() {
        return IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_add(y.absolute_value()));
    }
    if x.absolute_value() >= y.absolute_value() {
        return IntegerLiteral::with_negative(x.is_negative(), x.absolute_value().wrapping_sub(y.absolute_value()));
    }
    IntegerLiteral::with_negative(!x.is_negative(), y.absolute_value().wrapping_sub(x.absolute_value()))
}
