// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/ring-buffer.h

use crate::src::base::ring_buffer::BytesAndDurationBuffer;

impl BytesAndDurationBuffer {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).pos_ = 0;
        (*this).is_full_ = false;
    }
}
