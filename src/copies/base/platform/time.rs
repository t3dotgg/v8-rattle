// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::src::base::bits::SignedSaturatedSub64;
use crate::src::base::platform::time::{TimeBase_ThreadTicks, TimeBase_TimeTicks, TimeConstants, TimeDelta, TimeTicks};

impl TimeConstants {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { true }
}

impl TimeDelta {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.delta_ == p1.delta_ }
}

impl TimeBase_TimeTicks {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool {
        (*(&raw const self as *const TimeConstants)).op_eq(*(&raw const p1 as *const TimeConstants))
            && self.us_ == p1.us_
    }

    // Returns true if this object has not been initialized.
    //
    // Warning: Be careful when writing code that performs math on time values,
    // since it's possible to produce a valid "zero" result that should not be
    // interpreted as a "null" value.
    #[inline]
    pub unsafe fn IsNull(self) -> bool { self.us_ == 0 }
}

impl TimeBase_ThreadTicks {
    // For serializing only. Use FromInternalValue() to reconstitute. Please don't
    // use this and do arithmetic on it, as it is more error prone than using the
    // provided operators.
    #[inline]
    pub unsafe fn ToInternalValue(self) -> isize { self.us_ }
}

impl TimeBase_TimeTicks {
    // The amount of time since the origin (or "zero") point. This is a syntactic
    // convenience to aid in code readability, mainly for debugging/testing use
    // cases.
    //
    // Warning: While the Time subclass has a fixed origin point, the origin for
    // the other subclasses can vary each time the application is restarted.
    #[inline]
    pub unsafe fn since_origin(self) -> TimeDelta { TimeDelta::FromMicroseconds(self.us_) }

    #[inline]
    pub unsafe fn op_sub(self, delta: TimeDelta) -> TimeTicks {
        TimeTicks::new_isize(SignedSaturatedSub64(delta.delta_, self.us_).wrapping_neg())
    }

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
