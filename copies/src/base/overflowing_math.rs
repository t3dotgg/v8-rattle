// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/overflowing-math.h

#[inline]
pub unsafe fn NegateWithWraparound_i32(a: i32) -> i32 {
    if a == i32::MIN {
        return a;
    }
    a.wrapping_neg()
}
