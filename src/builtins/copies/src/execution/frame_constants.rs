// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/frame-constants.h

use crate::src::execution::frame_constants::{ApiAccessorExitFrameConstants, ExitFrameConstants};
use rt::{Place as _, Ptr, Text as _};

impl ApiAccessorExitFrameConstants {
    #[inline]
    pub unsafe fn get_extra_slots_count_from() -> i32 { Self::FIXED_SLOT_COUNT - ExitFrameConstants::FIXED_SLOT_COUNT }
}
