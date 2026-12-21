// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::src::base::platform::time::{TimeBase, TimeConstants, TimeDelta, TimeTicks};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

impl TimeConstants {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { true }
}

impl TimeDelta {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.delta == other.delta }
}

impl TimeBase<TimeTicks> {
    /// The amount of time since the origin (or "zero") point. This is a syntactic
    /// convenience to aid in code readability, mainly for debugging/testing use
    /// cases.
    ///
    /// Warning: While the Time subclass has a fixed origin point, the origin for
    /// the other subclasses can vary each time the application is restarted.
    #[inline]
    pub unsafe fn since_origin(self) -> TimeDelta { TimeDelta::from_microseconds(self.us) }
}
