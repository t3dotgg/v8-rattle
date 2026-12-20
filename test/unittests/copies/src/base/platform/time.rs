// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::src::base::bits::SignedSaturatedSub64;
use crate::src::base::platform::time::{
    ThreadTicks, Time, TimeBase_ThreadTicks, TimeBase_Time, TimeBase_TimeTicks, TimeConstants, TimeDelta, TimeTicks,
};

impl TimeBase_ThreadTicks {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool {
        (*(&raw const self as *const TimeConstants)).op_eq(*(&raw const p1 as *const TimeConstants))
            && self.us_ == p1.us_
    }
}

impl TimeBase_Time {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool {
        (*(&raw const self as *const TimeConstants)).op_eq(*(&raw const p1 as *const TimeConstants))
            && self.us_ == p1.us_
    }
}

impl TimeBase_TimeTicks {
    // Returns true if this object represents the maximum/minimum time.
    #[inline]
    pub unsafe fn IsMax(self) -> bool { self.us_ == isize::MAX }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: TimeTicks) -> *mut TimeTicks {
        (*this).us_ = other.base.us_;
        this as *mut TimeTicks
    }
}

impl TimeBase_ThreadTicks {
    // Compute the difference between two times.
    #[inline]
    pub unsafe fn op_sub(self, other: ThreadTicks) -> TimeDelta {
        TimeDelta::FromMicroseconds(self.us_.wrapping_sub(other.base.us_))
    }
}

impl TimeBase_Time {
    #[inline]
    pub unsafe fn op_sub(self, other: Time) -> TimeDelta {
        TimeDelta::FromMicroseconds(self.us_.wrapping_sub(other.base.us_))
    }

    #[inline]
    pub unsafe fn op_sub_TimeDelta(self, delta: TimeDelta) -> Time {
        Time::new_isize(SignedSaturatedSub64(delta.delta_, self.us_).wrapping_neg())
    }
}

impl TimeBase_TimeTicks {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, delta: TimeDelta) -> *mut TimeTicks {
        Self::op_assign(this, (*this).op_sub(delta))
    }
}

impl TimeBase_ThreadTicks {
    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering {
        let cmp: strong_ordering =
            (*(&raw const self as *const TimeConstants)).op_cmp(*(&raw const p1 as *const TimeConstants));
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp: strong_ordering = if self.us_ < p1.us_ {
            strong_ordering::less
        } else if self.us_ > p1.us_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }
}

impl TimeBase_Time {
    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering {
        let cmp: strong_ordering =
            (*(&raw const self as *const TimeConstants)).op_cmp(*(&raw const p1 as *const TimeConstants));
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp: strong_ordering = if self.us_ < p1.us_ {
            strong_ordering::less
        } else if self.us_ > p1.us_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }
}
