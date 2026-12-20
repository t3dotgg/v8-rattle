// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/basic-slot-set.h

use crate::src::heap::base::basic_slot_set::BasicSlotSet;

impl BasicSlotSet<4> {
    pub const CELL_SIZE_BYTES_LOG2: i32 = 2;
}
