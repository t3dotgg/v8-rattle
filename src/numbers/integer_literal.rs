// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/numbers/integer-literal-inl.h, src/numbers/integer-literal.h

#[inline]
pub unsafe fn op_shl(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::new(x.is_negative(), x.absolute_value().wrapping_shl(y.absolute_value() as u32))
}

#[inline]
pub unsafe fn op_add(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    if x.is_negative() == y.is_negative() {
        return IntegerLiteral::new(x.is_negative(), x.absolute_value().wrapping_add(y.absolute_value()));
    }
    if x.absolute_value() >= y.absolute_value() {
        return IntegerLiteral::new(x.is_negative(), x.absolute_value().wrapping_sub(y.absolute_value()));
    }
    IntegerLiteral::new(!x.is_negative(), y.absolute_value().wrapping_sub(x.absolute_value()))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntegerLiteral {
    pub negative_: bool,
    pub absolute_value_: usize,
}

impl IntegerLiteral {
    #[inline]
    pub unsafe fn new(negative: bool, absolute_value: usize) -> Self {
        let mut this = Self { negative_: negative, absolute_value_: absolute_value };
        if absolute_value == 0 {
            this.negative_ = false;
        }
        this
    }

    #[inline]
    pub unsafe fn new_usize(value: usize) -> Self { Self::new_usize_bool(value, true) }

    #[inline]
    pub unsafe fn is_negative(self) -> bool { self.negative_ }

    #[inline]
    pub unsafe fn absolute_value(self) -> usize { self.absolute_value_ }

    #[inline]
    pub unsafe fn To_i32(self) -> i32 {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v as i32
    }

    #[inline]
    pub unsafe fn To_usize(self) -> usize {
        let mut v = self.absolute_value_;
        if self.negative_ {
            v = (!v).wrapping_add(1);
        }
        v
    }

    #[inline]
    pub unsafe fn Compare(self, other: Self) -> i32 {
        if self.absolute_value_ == other.absolute_value_ {
            if self.absolute_value_ == 0 || self.negative_ == other.negative_ {
                return 0;
            }
            if self.negative_ { -1 } else { 1 }
        } else if self.absolute_value_ < other.absolute_value_ {
            if other.negative_ { 1 } else { -1 }
        } else if self.negative_ {
            -1
        } else {
            1
        }
    }

    #[inline]
    pub unsafe fn new_usize_bool(value: usize, perform_dcheck: bool) -> Self {
        let mut this = Self { negative_: false, absolute_value_: value };
        if value < 0 {
            this.negative_ = true;
            this.absolute_value_ = (!this.absolute_value_).wrapping_add(1);
        }
        if perform_dcheck {}
        this
    }
}

#[inline]
pub unsafe fn op_eq(x: IntegerLiteral, y: IntegerLiteral) -> bool { x.Compare(y) == 0 }

#[inline]
pub unsafe fn op_or(x: IntegerLiteral, y: IntegerLiteral) -> IntegerLiteral {
    IntegerLiteral::new(false, x.absolute_value() | y.absolute_value())
}
